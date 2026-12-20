use super::*;

#[test]
fn thumbnails_keep_only_fixed_size_rgb() {
    let source=include_bytes!("../../../../site/assets/hb.jpg");
    let pixels=thumbnail(source).unwrap();
    assert_eq!(pixels.len(),24576);
    assert_eq!(decode(&pixels).unwrap().size,[64,64]);
    assert!(decode("invalid").is_none());
    assert!(thumbnail(b"invalid").is_none());
}
