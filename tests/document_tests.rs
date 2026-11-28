use hello_rs::document::Document;

#[test]
fn new_document_starts_clean_and_becomes_dirty_after_editing() {
    let mut document = Document::new();
    assert!(!document.is_dirty());

    document.text_mut().push_str("Hello, world!");

    assert!(document.is_dirty());
    assert_eq!(document.text(), "Hello, world!");
}

#[test]
fn opens_existing_file_without_marking_it_dirty() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("notes.txt");
    std::fs::write(&path, "first line\nsecond line\n").unwrap();

    let document = Document::open(&path).unwrap();

    assert_eq!(document.path(), Some(path.as_path()));
    assert_eq!(document.text(), "first line\nsecond line\n");
    assert!(!document.is_dirty());
}

#[test]
fn missing_file_opens_as_a_new_document_and_can_be_saved() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("new-file.txt");
    let mut document = Document::open(&path).unwrap();

    assert_eq!(document.text(), "");
    assert!(!document.is_dirty());
    document.text_mut().push_str("new content");
    document.save(&path).unwrap();

    assert_eq!(std::fs::read_to_string(path).unwrap(), "new content");
    assert!(!document.is_dirty());
}

#[test]
fn saving_updates_the_file_and_clears_the_modified_state() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("notes.txt");
    std::fs::write(&path, "before").unwrap();
    let mut document = Document::open(&path).unwrap();
    document.text_mut().replace_range(.., "after");

    document.save(&path).unwrap();

    assert_eq!(std::fs::read_to_string(path).unwrap(), "after");
    assert!(!document.is_dirty());
}

#[test]
fn failed_save_preserves_unsaved_content_and_path() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("missing-parent").join("notes.txt");
    let mut document = Document::new();
    document.text_mut().push_str("unsaved");

    assert!(document.save(&path).is_err());
    assert_eq!(document.path(), None);
    assert_eq!(document.text(), "unsaved");
    assert!(document.is_dirty());
}

#[test]
fn unicode_content_is_preserved_when_opening_and_saving() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("unicode.txt");
    let content = "Héllo, 世界 🌍\n第二行";
    std::fs::write(&path, content).unwrap();
    let mut document = Document::open(&path).unwrap();

    document.save(&path).unwrap();

    assert_eq!(std::fs::read_to_string(path).unwrap(), content);
}
