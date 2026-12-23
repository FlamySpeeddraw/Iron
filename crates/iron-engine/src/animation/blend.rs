use super::{AnimationClip, PlaybackMode, Skeleton};
use crate::{EngineError, EngineResult, Transform};

pub(super) fn weight(value: f32) -> EngineResult<f32> {
    if !(0.0..=1.).contains(&value) {
        return Err(EngineError("Animation weight outside [0, 1]".into()));
    }
    Ok(value)
}
pub(super) fn mix(a: Transform, b: Transform, t: f32) -> EngineResult<Transform> {
    if t == 0. {
        return Ok(a);
    }
    if t == 1. {
        return Ok(b);
    }
    a.interpolate(b, t)
        .filter(|v| v.is_invertible())
        .ok_or_else(|| EngineError("Invalid blended transform".into()))
}

enum Source<'a> {
    Clip(&'a AnimationClip, PlaybackMode),
    Blend {
        left: usize,
        right: usize,
        factor: f32,
    },
}
struct Node<'a> {
    source: Source<'a>,
    active: bool,
    locals: Vec<Transform>,
}
pub struct BlendTree<'a> {
    skeleton: &'a Skeleton,
    nodes: Vec<Node<'a>>,
}
impl<'a> BlendTree<'a> {
    pub fn new(clip: &'a AnimationClip, mode: PlaybackMode) -> Self {
        let mut tree = Self {
            skeleton: clip.skeleton(),
            nodes: Vec::new(),
        };
        tree.push(Source::Clip(clip, mode));
        tree
    }
    pub fn skeleton(&self) -> &Skeleton {
        self.skeleton
    }
    fn push(&mut self, source: Source<'a>) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node {
            source,
            active: false,
            locals: vec![Transform::IDENTITY; self.skeleton.bones().len()],
        });
        id
    }
    pub fn add_clip(&mut self, clip: &'a AnimationClip, mode: PlaybackMode) -> EngineResult<usize> {
        if !self.skeleton.same_rig(clip.skeleton()) {
            return Err(EngineError("Incompatible blend clip".into()));
        }
        Ok(self.push(Source::Clip(clip, mode)))
    }
    pub fn blend(&mut self, left: usize, right: usize, factor: f32) -> EngineResult<usize> {
        if left.max(right) >= self.nodes.len() {
            return Err(EngineError("Unknown blend input".into()));
        }
        Ok(self.push(Source::Blend {
            left,
            right,
            factor: weight(factor)?,
        }))
    }
    pub fn set_weight(&mut self, node: usize, factor: f32) -> EngineResult<()> {
        let Some(Node {
            source: Source::Blend { factor: value, .. },
            ..
        }) = self.nodes.get_mut(node)
        else {
            return Err(EngineError("Expected blend node".into()));
        };
        *value = weight(factor)?;
        Ok(())
    }
    pub(super) fn sample(&mut self, time: f64) -> EngineResult<&[Transform]> {
        for node in &mut self.nodes {
            node.active = false;
        }
        self.nodes.last_mut().unwrap().active = true;
        for i in (0..self.nodes.len()).rev() {
            if self.nodes[i].active
                && let Source::Blend {
                    left,
                    right,
                    factor,
                } = self.nodes[i].source
            {
                self.nodes[left].active |= factor < 1.;
                self.nodes[right].active |= factor > 0.;
            }
        }
        for i in 0..self.nodes.len() {
            let (inputs, out) = self.nodes.split_at_mut(i);
            let node = &mut out[0];
            if !node.active {
                continue;
            }
            match node.source {
                Source::Clip(clip, mode) => clip.sample_locals(time, mode, &mut node.locals)?,
                Source::Blend {
                    left,
                    right,
                    factor,
                } => {
                    for (j, local) in node.locals.iter_mut().enumerate() {
                        *local = mix(inputs[left].locals[j], inputs[right].locals[j], factor)?;
                    }
                }
            }
        }
        Ok(&self.nodes.last().unwrap().locals)
    }
}
