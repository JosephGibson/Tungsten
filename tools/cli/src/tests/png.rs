use super::*;

#[test]
fn a_png_round_trips_and_compares_by_pixels() {
    let mut image = Rgba::filled([3, 2], [10, 20, 30, 255]);
    image.set(1, 1, [200, 0, 0, 128]);
    image.set(9, 9, [1, 1, 1, 1]);
    let bytes = encode(&image).unwrap();
    assert_eq!(encode(&image).unwrap(), bytes, "the same bytes run to run");
    let back = decode(&bytes).unwrap();
    assert_eq!(back, image);
    assert_eq!(back.get(1, 1), [200, 0, 0, 128]);
    // The same pixels in other bytes: an RGB PNG of an opaque image.
    let opaque = Rgba::filled([3, 2], [10, 20, 30, 255]);
    let rgb = image::RgbImage::from_raw(3, 2, [10, 20, 30].repeat(6)).unwrap();
    let mut other = std::io::Cursor::new(Vec::new());
    rgb.write_to(&mut other, ImageFormat::Png).unwrap();
    let other = other.into_inner();
    let opaque_bytes = encode(&opaque).unwrap();
    assert_ne!(other, opaque_bytes);
    assert!(same_pixels(&other, &opaque_bytes));
    assert!(!same_pixels(&bytes, &opaque_bytes));
    assert!(!same_pixels(b"not a png", &opaque_bytes));
    assert!(decode(b"not a png").is_err());
}
