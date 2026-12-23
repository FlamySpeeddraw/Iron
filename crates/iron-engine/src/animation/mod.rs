mod blend;
mod clip;
mod player;
pub use blend::BlendTree;
pub use player::{AnimationLayer, AnimationPlayer, AnimationState};
mod pose;
mod skeleton;

pub use clip::{AnimationClip, BoneTrack, Interpolation, Keyframe, PlaybackMode, TrackChannel};
pub use pose::SkeletonPose;
pub use skeleton::{Bone, Skeleton};

#[cfg(test)]
mod tests;
