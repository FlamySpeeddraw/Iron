use super::HEADER;
use crate::EntityId;

type Word = [u8; 4];

#[derive(Default)]
struct Snapshot {
    extent: [u32; 2],
    ids: Vec<EntityId>,
    data: Vec<Word>,
    palette: Vec<Word>,
}

pub(super) struct Temporal {
    pub enabled: bool,
    pub shutter: Option<f32>,
    previous: Snapshot,
    pending: Snapshot,
    submission: Option<u64>,
}

fn radical_inverse(mut i: u32, base: u32) -> f32 {
    let mut value = 0.;
    let mut factor = 1.;
    while i != 0 {
        factor /= base as f32;
        value += (i % base) as f32 * factor;
        i /= base;
    }
    value
}

impl Temporal {
    pub fn new(blur: bool) -> Self {
        Self {
            enabled: true,
            shutter: blur.then_some(0.5),
            previous: Snapshot::default(),
            pending: Snapshot::default(),
            submission: None,
        }
    }
    pub fn reset(&mut self) {
        self.previous.data.clear();
        self.submission = None;
    }
    pub fn prepare(
        &mut self,
        words: &mut Vec<Word>,
        capacity: usize,
        n: usize,
        ids: &[EntityId],
        extent: [u32; 2],
        submission: u64,
    ) {
        if let Some(last) = self.submission
            && last != submission
        {
            if last.checked_add(1) == Some(submission) {
                std::mem::swap(&mut self.previous, &mut self.pending);
            } else {
                self.previous.data.clear();
            }
            self.submission = None;
        }
        let mut delta = [0.; 2];
        if self.enabled {
            let sample = (submission % 8) as u32 + 1;
            let prior = (submission.wrapping_sub(1) % 8) as u32 + 1;
            delta = [
                radical_inverse(sample, 2) - radical_inverse(prior, 2),
                radical_inverse(prior, 3) - radical_inverse(sample, 3),
            ];
            let jitter = [
                (2. * radical_inverse(sample, 2) - 1.) / extent[0].max(1) as f32,
                (2. * radical_inverse(sample, 3) - 1.) / extent[1].max(1) as f32,
            ];
            for col in words[20..36].as_chunks_mut::<4>().0 {
                let w = f32::from_ne_bytes(col[3]);
                for (v, j) in col.iter_mut().zip(jitter) {
                    *v = (f32::from_ne_bytes(*v) + j * w).to_ne_bytes();
                }
            }
        }
        let start = HEADER + capacity * 28;
        words.resize(start, [0; 4]);
        let old = &self.previous;
        if old.extent == extent && old.ids == ids && old.data.len() == 20 + n * 24 {
            words.extend_from_slice(&old.data[..20]);
            super::push(
                words,
                [
                    delta[0],
                    delta[1],
                    self.shutter.unwrap_or_default(),
                    f32::from(self.enabled),
                ],
            );
            words.extend_from_slice(&old.data[20..]);
        } else {
            words.resize(start + 24, [0; 4]);
        }
    }
    pub fn append_palette(&self, words: &mut Vec<Word>, len: usize) {
        if len == 0 {
            return;
        }
        if self.previous.palette.len() == len {
            words.extend_from_slice(&self.previous.palette);
        } else {
            words.extend_from_within(words.len() - len..);
        }
    }
    pub fn capture(
        &mut self,
        words: &[Word],
        n: usize,
        ids: &[EntityId],
        extent: [u32; 2],
        submission: u64,
        palette_words: usize,
    ) {
        if !self.enabled && self.shutter.unwrap_or_default() == 0. {
            self.reset();
            return;
        }
        let next = &mut self.pending;
        next.palette.clear();
        next.palette.extend_from_slice(
            &words[words.len() - 2 * palette_words..words.len() - palette_words],
        );
        next.extent = extent;
        next.ids.clear();
        next.ids.extend_from_slice(ids);
        next.data.clear();
        next.data.extend_from_slice(&words[20..36]);
        next.data.extend_from_slice(&words[8..11]);
        next.data.push(1f32.to_ne_bytes());
        next.data.extend_from_slice(&words[HEADER..HEADER + n * 24]);
        self.submission = Some(submission);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_tracks_only_the_last_submitted_pose() {
        let mut state = Temporal::new(false);
        for (submission, current, expected) in
            [(0, 1, 1), (0, 2, 2), (1, 3, 2), (1, 4, 2), (2, 5, 4)]
        {
            let mut data = vec![[0; 4]; HEADER + 28];
            state.prepare(&mut data, 1, 1, &[], [640, 480], submission);
            data.push([current; 4]);
            state.append_palette(&mut data, 1);
            assert_eq!(data.last(), Some(&[expected; 4]));
            state.capture(&data, 1, &[], [640, 480], submission, 1);
        }
    }
    #[test]
    fn only_submitted_frames_become_history() {
        let mut state = Temporal::new(false);
        let start = HEADER + 28;
        let mut data = vec![[0; 4]; start];
        data[35] = 1f32.to_ne_bytes();
        let initial = data.clone();
        state.prepare(&mut data, 1, 1, &[], [640, 480], 0);
        assert_ne!(data[33], initial[33]);
        state.capture(&data, 1, &[], [640, 480], 0, 0);
        for (submission, width, valid) in [
            (0, 640, false),
            (1, 640, true),
            (1, 800, false),
            (1, 640, true),
        ] {
            data.clone_from(&initial);
            state.prepare(&mut data, 1, 1, &[], [width, 480], submission);
            assert_eq!(data[start + 19] == 1f32.to_ne_bytes(), valid);
        }
        state.reset();
        state.prepare(&mut data, 1, 1, &[], [640, 480], 1);
        assert_eq!(data[start + 19], [0; 4]);
    }
}
