mod clip;
mod pose;
mod skeleton;

pub use clip::{AnimationClip, BoneTrack, Interpolation, Keyframe, PlaybackMode};
pub use pose::SkeletonPose;
pub use skeleton::{Bone, Skeleton};

#[cfg(test)]
mod tests;
