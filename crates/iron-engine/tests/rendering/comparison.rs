use engine::{SampledFormat, SampledTexture};

pub fn compare(
    image: &SampledTexture,
    extent: [u32; 2],
    tolerance: [u8; 4],
    reference: impl Fn(u32, u32) -> [u8; 4],
) -> Result<(), String> {
    if image.size() != extent || image.format() != SampledFormat::Rgba8 || image.levels() != 1 {
        return Err(format!(
            "Expected {extent:?} RGBA8 frame, got {:?} {:?} with {} levels",
            image.size(),
            image.format(),
            image.levels()
        ));
    }
    let mut worst = [0u8; 4];
    let mut failures = 0usize;
    let mut first = None;
    for (index, pixel) in image.data().as_chunks::<4>().0.iter().enumerate() {
        let x = (index % extent[0] as usize) as u32;
        let y = (index / extent[0] as usize) as u32;
        let expected = reference(x, y);
        let mut outside = false;
        for c in 0..4 {
            let delta = pixel[c].abs_diff(expected[c]);
            worst[c] = worst[c].max(delta);
            outside |= delta > tolerance[c];
        }
        if outside {
            failures += 1;
            first.get_or_insert((x, y, *pixel, expected));
        }
    }
    if let Some((x, y, actual, expected)) = first {
        return Err(format!(
            "{failures} pixels outside {tolerance:?}, peak error {worst:?}, first at ({x}, {y}): got {actual:?}, expected {expected:?}"
        ));
    }
    Ok(())
}

#[test]
fn comparison_checks_every_channel_and_pixel() {
    let frame = SampledTexture::new([2, 2], SampledFormat::Rgba8, 1, vec![10; 16]).unwrap();
    assert!(compare(&frame, [2, 2], [1, 1, 1, 0], |_, _| [9, 11, 10, 10]).is_ok());
    assert!(compare(&frame, [2, 2], [1, 1, 1, 0], |_, _| [10, 10, 10, 11]).is_err());
    assert!(compare(&frame, [1, 4], [0; 4], |_, _| [10; 4]).is_err());
    let error = compare(&frame, [2, 2], [1; 4], |x, y| {
        if x == 1 && y == 0 { [12; 4] } else { [10; 4] }
    })
    .unwrap_err();
    assert!(error.contains("first at (1, 0)"));
}
