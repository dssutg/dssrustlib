use crate::file::*;

#[test]
fn test_remove_filename_extension_handles_posix_and_windows_separators() {
    assert_eq!(remove_filename_extension("dir/file.txt"), "dir/file");
    assert_eq!(remove_filename_extension("dir\\file.txt"), "dir\\file");
    assert_eq!(
        remove_filename_extension("dir.with.dot/file"),
        "dir.with.dot/file"
    );
    assert_eq!(remove_filename_extension("name"), "name");
    return;
}
