use super::RenderGraphView;
use std::fmt::Write;

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\0', "\u{fffd}")
}

impl RenderGraphView<'_> {
    pub fn to_dot(&self) -> String {
        let mut out = format!(
            "digraph render {{\nrankdir=LR;\nlabel=\"{}\";\n",
            escape(self.graph.name())
        );
        for (i, p) in self.passes.iter().enumerate() {
            writeln!(
                out,
                "p{i} [shape=box,label=\"P{i} {}\\n{:?}\"];",
                escape(p.name()),
                p.kind()
            )
            .unwrap();
        }
        for (a, b) in &self.edges {
            writeln!(out, "p{a} -> p{b};").unwrap();
        }
        for (i, row) in self.rows.values().enumerate() {
            writeln!(
                out,
                "r{i} [label=\"{}\\n{:?} {:?}\\n{}\"];",
                escape(row.resource.name()),
                row.resource.kind(),
                row.resource.lifetime(),
                self.labels(row)
            )
            .unwrap();
            for &(p, mode) in &row.accesses {
                if mode.is_read() {
                    writeln!(out, "r{i} -> p{p} [label=R,style=dashed];").unwrap();
                }
                if mode.is_write() {
                    writeln!(out, "p{p} -> r{i} [label=W,style=dashed];").unwrap();
                }
            }
        }
        out.push_str("}\n");
        out
    }
}
