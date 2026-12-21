pub(crate) fn image_bytes(mut width: u32, mut height: u32, levels: u32, pixel_bytes: usize) -> u64 {
    let mut total = 0u64;
    for _ in 0..levels {
        total = total.saturating_add(
            u64::from(width)
                .saturating_mul(u64::from(height))
                .saturating_mul(pixel_bytes as u64),
        );
        width = (width / 2).max(1);
        height = (height / 2).max(1);
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mip_chain() {
        assert_eq!(image_bytes(4, 4, 3, 4), 84);
    }
}
