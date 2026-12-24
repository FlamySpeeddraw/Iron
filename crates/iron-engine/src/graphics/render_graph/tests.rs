use super::*;

fn create_resource(graph: &mut RenderGraph, name: &str) -> RenderResourceId {
    graph
        .add_resource(name, RenderResourceDescriptor::uniform_buffer(64))
        .unwrap()
}

#[test]
fn graph_creation() {
    let graph = RenderGraph::new();

    assert!(graph.is_empty());
    assert_eq!(graph.revision(), 0);
}

#[test]
fn resource_registration() {
    let mut graph = RenderGraph::new();

    let resource = create_resource(&mut graph, "Buffer");

    assert_eq!(graph.resource_count(), 1);
    assert_eq!(graph.find_resource("Buffer"), Some(resource));
    assert!(graph.contains_resource(resource));
}

#[test]
fn duplicate_resource_name() {
    let mut graph = RenderGraph::new();

    create_resource(&mut graph, "Buffer");

    assert!(
        graph
            .add_resource("Buffer", RenderResourceDescriptor::uniform_buffer(64),)
            .is_err()
    );
}

#[test]
fn foreign_resource_rejected() {
    let mut first = RenderGraph::new();
    let mut second = RenderGraph::new();

    let resource = create_resource(&mut first, "Buffer");

    assert!(
        second
            .add_pass(RenderPassDescriptor::graphics("Pass").read(resource),)
            .is_err()
    );
}

#[test]
fn resource_in_use() {
    let mut graph = RenderGraph::new();

    let resource = create_resource(&mut graph, "Buffer");

    graph
        .add_pass(RenderPassDescriptor::graphics("Writer").write(resource))
        .unwrap();

    assert!(matches!(
        graph.remove_resource(resource),
        Err(RenderGraphError::ResourceInUse(_)),
    ));
}

#[test]
fn read_after_write() {
    let mut graph = RenderGraph::new();

    let resource = create_resource(&mut graph, "Buffer");

    let writer = graph
        .add_pass(RenderPassDescriptor::graphics("Writer").write(resource))
        .unwrap();

    let reader = graph
        .add_pass(RenderPassDescriptor::graphics("Reader").read(resource))
        .unwrap();

    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();

    assert_eq!(compiled.execution_order(), &[writer, reader],);

    assert_eq!(compiled.dependencies().edge_count(), 1);
}

#[test]
fn write_after_read() {
    let mut graph = RenderGraph::new();

    let resource = graph
        .add_resource(
            "Buffer",
            RenderResourceDescriptor::uniform_buffer(64).external(),
        )
        .unwrap();

    let reader = graph
        .add_pass(RenderPassDescriptor::graphics("Reader").read(resource))
        .unwrap();

    let writer = graph
        .add_pass(RenderPassDescriptor::graphics("Writer").write(resource))
        .unwrap();

    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();

    assert!(
        compiled
            .dependencies()
            .dependencies(writer)
            .unwrap()
            .contains(&reader)
    );
}

#[test]
fn uninitialized_resource() {
    let mut graph = RenderGraph::new();

    let resource = create_resource(&mut graph, "Buffer");

    graph
        .add_pass(RenderPassDescriptor::graphics("Reader").read(resource))
        .unwrap();

    assert!(matches!(
        RenderGraphCompiler::new().compile(&graph),
        Err(RenderGraphError::UninitializedResource { .. }),
    ));
}

#[test]
fn cyclic_dependency() {
    let mut graph = RenderGraph::new();

    let first = graph
        .add_pass(RenderPassDescriptor::graphics("First"))
        .unwrap();

    let second = graph
        .add_pass(RenderPassDescriptor::graphics("Second").with_dependency(first))
        .unwrap();

    graph
        .replace_pass(
            first,
            RenderPassDescriptor::graphics("First").with_dependency(second),
        )
        .unwrap();

    assert!(matches!(
        RenderGraphCompiler::new().compile(&graph),
        Err(RenderGraphError::CyclicDependency),
    ));
}

#[test]
fn stale_compilation() {
    let mut graph = RenderGraph::new();

    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();

    graph
        .add_pass(RenderPassDescriptor::graphics("New Pass"))
        .unwrap();

    assert!(!compiled.is_current(&graph));
}

#[test]
fn transient_aliasing() {
    let mut graph = RenderGraph::new();

    let first = create_resource(&mut graph, "First");
    let second = create_resource(&mut graph, "Second");

    graph
        .add_pass(RenderPassDescriptor::graphics("Write First").write(first))
        .unwrap();

    graph
        .add_pass(RenderPassDescriptor::graphics("Read First").read(first))
        .unwrap();

    graph
        .add_pass(RenderPassDescriptor::graphics("Write Second").write(second))
        .unwrap();

    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();

    assert_eq!(compiled.allocation_count(), 1);
    assert_eq!(compiled.saved_allocations(), 1);
    let view = compiled.visualization(&graph).unwrap();
    let mut inspection = view.inspect_resources([640, 480]);
    let item = inspection.next().unwrap();
    assert_eq!((item.reads, item.writes, item.warning), (1, 1, None));
    assert_eq!(item.estimated_bytes, Some(64));
    assert_eq!(item.last_state, Some(crate::ResourceState::UniformRead));
    assert_eq!(
        inspection.next().unwrap().warning,
        Some(ResourceWarning::UnconsumedWrite)
    );
    let text = view.to_string();
    assert_eq!(text.matches("A0 shared").count(), 2);
    assert!(text.contains(" W  R  . "));
    assert!(text.contains("P0 -> P1"));
    assert!(text.contains("P0..P1  A0 shared"));
    assert!(text.contains("P2..P2  A0 shared"));
    let dot = view.to_dot();
    assert!(dot.contains("p0 -> p1;"));
    assert!(dot.contains("p0 -> r0 [label=W"));
    assert!(dot.contains("r0 -> p1 [label=R"));

    assert_eq!(
        compiled.allocation_slot(first),
        compiled.allocation_slot(second),
    );
}

#[test]
fn overlapping_resources_cannot_alias() {
    let mut graph = RenderGraph::new();

    let first = create_resource(&mut graph, "First");
    let second = create_resource(&mut graph, "Second");

    graph
        .add_pass(
            RenderPassDescriptor::graphics("Write")
                .write(first)
                .write(second),
        )
        .unwrap();

    graph
        .add_pass(
            RenderPassDescriptor::graphics("Read")
                .read(first)
                .read(second),
        )
        .unwrap();

    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();

    assert_eq!(compiled.allocation_count(), 2);
    assert_eq!(compiled.saved_allocations(), 0);
}

#[test]
fn persistent_resources_cannot_alias() {
    let mut graph = RenderGraph::new();

    let descriptor = RenderResourceDescriptor::uniform_buffer(64).persistent();

    let first = graph.add_resource("First", descriptor).unwrap();

    let second = graph.add_resource("Second", descriptor).unwrap();

    graph
        .add_pass(RenderPassDescriptor::graphics("First").write(first))
        .unwrap();

    graph
        .add_pass(RenderPassDescriptor::graphics("Second").write(second))
        .unwrap();

    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();

    assert_eq!(compiled.allocation_count(), 2);
}

#[test]
fn execute_graph() {
    let mut graph = RenderGraph::new();

    let first = graph
        .add_pass(RenderPassDescriptor::graphics("First"))
        .unwrap();

    let second = graph
        .add_pass(RenderPassDescriptor::graphics("Second").with_dependency(first))
        .unwrap();

    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();

    let mut executor = RenderGraphExecutor::new();
    let mut executed = Vec::new();

    executor
        .execute(&graph, &compiled, |_, pass| {
            executed.push(pass.id());
            Ok(())
        })
        .unwrap();

    assert_eq!(executed, vec![first, second]);
    assert_eq!(executor.executed_passes(), 2);
}

#[test]
fn pool_reuses_allocations() {
    let mut graph = RenderGraph::new();

    let resource = create_resource(&mut graph, "Buffer");

    graph
        .add_pass(RenderPassDescriptor::graphics("Write").write(resource))
        .unwrap();

    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();

    let mut pool = TransientResourcePool::<usize>::new();
    let mut allocation_count = 0;

    for _ in 0..2 {
        pool.prepare(
            &compiled,
            1920,
            1080,
            |_, _| {
                allocation_count += 1;
                Ok(allocation_count)
            },
            |_| {},
        )
        .unwrap();
    }

    assert_eq!(allocation_count, 1);
    assert_eq!(pool.resource(&compiled, resource, 0), Some(&1));
    assert_eq!(pool.resource(&compiled, resource, 1), None);

    pool.destroy(|_| {});

    assert!(pool.is_empty());
}

#[test]
fn synchronization_tracks_physical_aliases() {
    use crate::ResourceState::*;
    let mut graph = RenderGraph::new();
    let a = create_resource(&mut graph, "A");
    let b = create_resource(&mut graph, "B");
    for pass in [
        RenderPassDescriptor::transfer("Upload").write(a),
        RenderPassDescriptor::graphics("Consume").read(a),
        RenderPassDescriptor::transfer("Overwrite").write(b),
    ] {
        graph.add_pass(pass).unwrap();
    }
    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();
    assert_eq!(compiled.allocation_count(), 1);
    assert_eq!(compiled.pass_barriers(0).unwrap()[0].before, Undefined);
    assert_eq!(
        compiled.pass_barriers(1).unwrap()[0],
        crate::ResourceBarrier::new(BufferCopyWrite, UniformRead)
    );
    assert_eq!(
        compiled.pass_barriers(2).unwrap()[0],
        crate::ResourceBarrier::new(UniformRead, BufferCopyWrite)
    );
    assert!(compiled.pass_barriers(3).is_none());
}
#[test]
fn compute_visibility_follows_consumer_access() {
    use crate::ResourceState::*;
    let mut graph = RenderGraph::new();
    let a = graph
        .add_resource(
            "Output",
            RenderResourceDescriptor::shader_storage_buffer(64),
        )
        .unwrap();
    for pass in [
        RenderPassDescriptor::compute("Produce").write(a),
        RenderPassDescriptor::graphics("Read").read(a),
        RenderPassDescriptor::graphics("Read again").read(a),
        RenderPassDescriptor::transfer("Download").read(a),
    ] {
        graph.add_pass(pass).unwrap();
    }
    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();
    assert_eq!(
        compiled.pass_barriers(1).unwrap()[0],
        crate::ResourceBarrier::new(StorageWrite, StorageRead)
    );
    assert!(!compiled.pass_barriers(2).unwrap()[0].requires_ordering());
    assert_eq!(
        compiled.pass_barriers(3).unwrap()[0],
        crate::ResourceBarrier::new(StorageWrite, BufferCopyRead)
    );
}

#[test]
fn visualization_rejects_foreign_and_stale_graphs() {
    let mut graph = RenderGraph::new();
    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();
    assert!(
        compiled
            .visualization(&graph)
            .unwrap()
            .to_string()
            .contains("0 passes")
    );
    assert!(matches!(
        compiled.visualization(&RenderGraph::new()),
        Err(RenderGraphError::StaleCompilation)
    ));
    create_resource(&mut graph, "Added");
    assert!(matches!(
        compiled.visualization(&graph),
        Err(RenderGraphError::StaleCompilation)
    ));
}

#[test]
fn visualization_escapes_labels_and_preserves_unused_resources() {
    let mut graph = RenderGraph::new();
    create_resource(&mut graph, "Buffer\"&\\");
    let compiled = RenderGraphCompiler::new().compile(&graph).unwrap();
    let view = compiled.visualization(&graph).unwrap();
    let text = view.to_string();
    assert!(text.contains("Buffer\"&\\"));
    assert_eq!(
        view.inspect_resources([1, 1]).next().unwrap().warning,
        Some(ResourceWarning::Unused)
    );
    assert!(text.contains("Unused"));
    assert!(view.to_dot().contains("Buffer\\\"&\\\\"));
}
