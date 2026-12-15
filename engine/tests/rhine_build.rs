use std::{
    fs,
    path::Path,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn rhine_changes_only_the_blog_index_and_adds_assets() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = std::env::temp_dir().join(format!("cat-rhine-{}-{unique}", std::process::id()));
    struct RemoveFixture(std::path::PathBuf);
    impl Drop for RemoveFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = RemoveFixture(fixture.clone());
    let input = fixture.join("markdown");
    let sources = input.join("posts");
    fs::create_dir_all(&sources).unwrap();
    for (file, body) in [
        (
            "2026-01-03-fresh.md",
            "---\ntitle: New & <live>\ntags: [Rust, Tools, Rust]\n---\nNew entry",
        ),
        (
            "2026-01-01-old.md",
            "---\ntitle: Old entry\ntags: [Rust]\n---\nOld entry",
        ),
        (
            "2026-01-02-loose.md",
            "---\ntitle: No tag\n---\nUnclassified",
        ),
        (
            "2026-01-04-private.md",
            "---\ntitle: Omit this draft\ndraft: true\n---\nDraft body",
        ),
    ] {
        fs::write(sources.join(file), body).unwrap();
    }
    let build = |theme: Option<&str>| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cat-blog-engine"));
        cmd.current_dir(&fixture).arg("build");
        if let Some(theme) = theme {
            cmd.args(["--theme", theme]);
        }
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    build(None);
    let plain = fixture.join("html");
    build(Some("rhine"));
    let rhine = fixture.join("html-rhine");
    for file in [
        "index.html",
        "feed.xml",
        "search.json",
        "blog/fresh/index.html",
        "tags/Rust/index.html",
    ] {
        assert_eq!(
            fs::read(plain.join(file)).unwrap(),
            fs::read(rhine.join(file)).unwrap(),
            "{file}"
        );
    }
    let index = |dir: &Path| fs::read_to_string(dir.join("blog/index.html")).unwrap();
    assert!(!index(&plain).contains("/rhine.css"));
    let archive = index(&rhine);
    assert!(archive.contains("未分类"));
    assert!(archive.contains("New &amp; &lt;live&gt;"));
    assert!(!archive.contains("Omit this draft"));
    assert_eq!(archive.matches("href=\"/blog/fresh/\"").count(), 1);
    assert!(archive.find("/blog/fresh/") < archive.find("/blog/old/"));
    assert!(rhine.join("rhine.js").is_file());
    assert!(rhine.join("rhine-scene.js").is_file());
    assert!(archive.contains("scene-mount"));
    assert!(!plain.join("rhine.js").exists());
    let invalid = Command::new(env!("CARGO_BIN_EXE_cat-blog-engine"))
        .current_dir(&fixture)
        .args(["build", "--theme", "typo"])
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(2));
}
