use super::{Skeleton, SkeletonPose, skeleton::validated};
use crate::{EngineError, EngineResult, Transform};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation {
    Step,
    Linear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackMode {
    Once,
    Loop,
}

#[derive(Debug, Clone, Copy)]
pub struct Keyframe {
    pub time: f32,
    pub local: Transform,
}

#[derive(Debug)]
pub struct BoneTrack {
    pub bone: usize,
    pub interpolation: Interpolation,
    pub keys: Vec<Keyframe>,
}

impl BoneTrack {
    pub(super) fn at(&self, time: f32) -> EngineResult<Transform> {
        let next = self.keys.partition_point(|key| key.time <= time);
        let a = self.keys[next.saturating_sub(1)];
        if next == 0
            || next == self.keys.len()
            || a.time == time
            || self.interpolation == Interpolation::Step
        {
            return Ok(a.local);
        }
        let b = self.keys[next];
        let t = (time - a.time) / (b.time - a.time);
        let local = a
            .local
            .interpolate(b.local, t)
            .ok_or_else(|| EngineError("Invalid interpolated transform".into()))?;
        if !local.is_invertible() {
            return Err(EngineError("Singular interpolated bone scale".into()));
        }
        Ok(local)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackChannel {
    Transform,
    Translation,
    Rotation,
    Scale,
}
#[derive(Debug)]
pub struct AnimationClip {
    skeleton: Skeleton,
    duration: f32,
    tracks: Vec<BoneTrack>,
    channels: Vec<TrackChannel>,
}
impl AnimationClip {
    pub fn new(skeleton: &Skeleton, duration: f32, tracks: Vec<BoneTrack>) -> EngineResult<Self> {
        Self::from_channels(
            skeleton,
            duration,
            tracks.into_iter().map(|t| (t, TrackChannel::Transform)),
        )
    }
    pub fn from_channels(
        skeleton: &Skeleton,
        duration: f32,
        tracks: impl IntoIterator<Item = (BoneTrack, TrackChannel)>,
    ) -> EngineResult<Self> {
        let (mut tracks, channels): (Vec<_>, Vec<_>) = tracks.into_iter().unzip();
        if !duration.is_finite() || duration <= 0. || tracks.is_empty() {
            return Err(EngineError(
                "Expected positive clip duration and animation tracks".into(),
            ));
        }
        let mut used = vec![0u8; skeleton.bones().len()];
        for (track, channel) in tracks.iter_mut().zip(&channels) {
            let mask = match channel {
                TrackChannel::Transform => 7,
                TrackChannel::Translation => 1,
                TrackChannel::Rotation => 2,
                TrackChannel::Scale => 4,
            };
            if track.bone >= used.len() || used[track.bone] & mask != 0 || track.keys.is_empty() {
                return Err(EngineError("Invalid or duplicate bone track".into()));
            }
            used[track.bone] |= mask;
            let mut last = None;
            for key in &mut track.keys {
                if !(0.0..=duration).contains(&key.time) || last.is_some_and(|t| key.time <= t) {
                    return Err(EngineError(
                        "Expected strictly increasing key times within the clip".into(),
                    ));
                }
                key.local = validated(key.local)?;
                last = Some(key.time);
            }
        }
        Ok(Self {
            skeleton: skeleton.clone(),
            duration,
            tracks,
            channels,
        })
    }
    pub fn duration(&self) -> f32 {
        self.duration
    }
    pub fn skeleton(&self) -> &Skeleton {
        &self.skeleton
    }
    pub fn channels(&self) -> &[TrackChannel] {
        &self.channels
    }
    pub fn tracks(&self) -> &[BoneTrack] {
        &self.tracks
    }
    pub fn sample(
        &self,
        time: f32,
        mode: PlaybackMode,
        pose: &mut SkeletonPose,
    ) -> EngineResult<()> {
        if !time.is_finite() || !self.skeleton.same_rig(pose.skeleton()) {
            return Err(EngineError(
                "Invalid sample time or incompatible skeleton".into(),
            ));
        }
        pose.write_locals(|locals| self.sample_locals(time.into(), mode, locals))
    }
    pub(super) fn sample_locals(
        &self,
        time: f64,
        mode: PlaybackMode,
        locals: &mut [Transform],
    ) -> EngineResult<()> {
        let duration = f64::from(self.duration);
        let t = match mode {
            PlaybackMode::Once => time.clamp(0., duration),
            PlaybackMode::Loop => time.rem_euclid(duration),
        } as f32;
        for (local, bone) in locals.iter_mut().zip(self.skeleton.bones()) {
            *local = bone.bind_local;
        }
        for (track, channel) in self.tracks.iter().zip(&self.channels) {
            let value = track.at(t)?;
            let local = &mut locals[track.bone];
            match channel {
                TrackChannel::Transform => *local = value,
                TrackChannel::Translation => local.position = value.position,
                TrackChannel::Rotation => local.rotation = value.rotation,
                TrackChannel::Scale => local.scale = value.scale,
            }
        }
        Ok(())
    }
}
