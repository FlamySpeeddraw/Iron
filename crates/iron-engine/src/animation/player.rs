use super::{
    BlendTree, SkeletonPose,
    blend::{mix, weight},
};
use crate::{EngineError, EngineResult};

pub struct AnimationState<'a> {
    tree: BlendTree<'a>,
    time: f64,
}
impl<'a> AnimationState<'a> {
    pub fn new(tree: BlendTree<'a>) -> Self {
        Self { tree, time: 0. }
    }
    pub fn time(&self) -> f64 {
        self.time
    }
    pub fn set_weight(&mut self, node: usize, value: f32) -> EngineResult<()> {
        self.tree.set_weight(node, value)
    }
}
pub struct AnimationLayer<'a> {
    state: AnimationState<'a>,
    mask: Vec<f32>,
    factor: f32,
}
impl<'a> AnimationLayer<'a> {
    pub fn new(tree: BlendTree<'a>, mask: Vec<f32>, factor: f32) -> EngineResult<Self> {
        if mask.len() != tree.skeleton().bones().len()
            || mask.iter().any(|v| !(0.0..=1.).contains(v))
        {
            return Err(EngineError("Invalid animation layer mask".into()));
        }
        Ok(Self {
            state: AnimationState::new(tree),
            mask,
            factor: weight(factor)?,
        })
    }
    pub fn set_weight(&mut self, value: f32) -> EngineResult<()> {
        self.factor = weight(value)?;
        Ok(())
    }
}
#[derive(Clone, Copy)]
struct Transition {
    target: usize,
    elapsed: f64,
    duration: f64,
}
pub struct AnimationPlayer<'a> {
    states: Vec<AnimationState<'a>>,
    current: usize,
    transition: Option<Transition>,
    layers: Vec<AnimationLayer<'a>>,
}
impl<'a> AnimationPlayer<'a> {
    pub fn new(initial: AnimationState<'a>) -> Self {
        Self {
            states: vec![initial],
            current: 0,
            transition: None,
            layers: Vec::new(),
        }
    }
    pub fn current(&self) -> usize {
        self.current
    }
    pub fn target(&self) -> Option<usize> {
        self.transition.map(|t| t.target)
    }
    pub fn state(&self, index: usize) -> Option<&AnimationState<'a>> {
        self.states.get(index)
    }
    pub fn set_node_weight(&mut self, state: usize, node: usize, value: f32) -> EngineResult<()> {
        self.states
            .get_mut(state)
            .ok_or_else(|| EngineError("Unknown animation state".into()))?
            .set_weight(node, value)
    }
    fn check(&self, state: &AnimationState) -> EngineResult<()> {
        if !self.states[0]
            .tree
            .skeleton()
            .same_rig(state.tree.skeleton())
        {
            return Err(EngineError("Incompatible animation state".into()));
        }
        Ok(())
    }
    pub fn add_state(&mut self, state: AnimationState<'a>) -> EngineResult<usize> {
        self.check(&state)?;
        self.states.push(state);
        Ok(self.states.len() - 1)
    }
    pub fn add_layer(&mut self, layer: AnimationLayer<'a>) -> EngineResult<usize> {
        self.check(&layer.state)?;
        self.layers.push(layer);
        Ok(self.layers.len() - 1)
    }
    pub fn set_layer_weight(&mut self, index: usize, value: f32) -> EngineResult<()> {
        self.layers
            .get_mut(index)
            .ok_or_else(|| EngineError("Unknown animation layer".into()))?
            .set_weight(value)
    }
    pub fn reset(&mut self) {
        self.current = 0;
        self.transition = None;
        for state in &mut self.states {
            state.time = 0.;
        }
        for layer in &mut self.layers {
            layer.state.time = 0.;
        }
    }
    pub fn transition_to(&mut self, target: usize, duration: f32) -> EngineResult<()> {
        if target >= self.states.len() || !duration.is_finite() || duration < 0. {
            return Err(EngineError("Invalid animation transition".into()));
        }
        if duration == 0. {
            self.transition = None;
            self.current = target;
        } else {
            if self.transition.is_some() || target == self.current {
                return Err(EngineError(
                    "Expected a distinct state and no active fade".into(),
                ));
            }
            self.transition = Some(Transition {
                target,
                elapsed: 0.,
                duration: duration.into(),
            });
        }
        self.states[target].time = 0.;
        Ok(())
    }
    pub fn advance(&mut self, dt: f32, pose: &mut SkeletonPose) -> EngineResult<()> {
        if !dt.is_finite() || dt < 0. || !self.states[0].tree.skeleton().same_rig(pose.skeleton()) {
            return Err(EngineError("Invalid animation step or pose".into()));
        }
        let dt = f64::from(dt);
        let mut fade = self.transition;
        let factor = fade.as_mut().map_or(0., |t| {
            t.elapsed = (t.elapsed + dt).min(t.duration);
            (t.elapsed / t.duration) as f32
        });
        pose.write_locals(|locals| {
            if factor < 1. {
                let state = &mut self.states[self.current];
                locals.copy_from_slice(state.tree.sample(state.time + dt)?);
            }
            if let Some(t) = fade
                && factor > 0.
            {
                let state = &mut self.states[t.target];
                let next = state.tree.sample(state.time + dt)?;
                for (local, &target) in locals.iter_mut().zip(next) {
                    *local = mix(*local, target, factor)?;
                }
            }
            for layer in &mut self.layers {
                if layer.factor == 0. {
                    continue;
                }
                let values = layer.state.tree.sample(layer.state.time + dt)?;
                for ((local, &target), &mask) in locals.iter_mut().zip(values).zip(&layer.mask) {
                    *local = mix(*local, target, mask * layer.factor)?;
                }
            }
            Ok(())
        })?;
        self.states[self.current].time += self
            .transition
            .map_or(dt, |t| dt.min(t.duration - t.elapsed));
        if let Some(t) = fade {
            self.states[t.target].time += dt;
            if t.elapsed >= t.duration {
                self.current = t.target;
                fade = None;
            }
        }
        self.transition = fade;
        for layer in &mut self.layers {
            layer.state.time += dt;
        }
        Ok(())
    }
}
