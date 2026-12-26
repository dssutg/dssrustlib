use tinyjson::ParseFlags;

#[test]
fn combination() {
    let f = ParseFlags::COMMENTS | ParseFlags::OPTCOLON | ParseFlags::USEREPCHR;
    assert!(f.contains(ParseFlags::COMMENTS));
    assert!(f.contains(ParseFlags::COMMENTS | ParseFlags::USEREPCHR));
    assert!(!f.contains(ParseFlags::IDENTSTR));
    assert!(f.intersects(ParseFlags::OPTCOMMA | ParseFlags::OPTCOLON));
    assert_eq!(f.bits(), 0x085);
}

#[test]
fn defaults() {
    assert_eq!(ParseFlags::default(), ParseFlags::EMPTY);
    let mut f = ParseFlags::COMMENTS;
    f |= ParseFlags::IDENTSTR;
    assert!(f.contains(ParseFlags::IDENTSTR));
}
