use super::*;
use std::collections::BTreeMap;
#[test]
fn persistent_allowlist() {
    let root = std::env::temp_dir().join(crate::secret());
    fs::create_dir_all(root.join("runtime")).unwrap();
    let mut lib = Library::load(&root);
    assert!(lib.change("youtube", false).is_err());
    assert!(lib.change("file:///test", true).is_err());
    assert!(lib.resolve("spotify").is_err());
    assert!(lib.change("spotify", true).is_ok());
    let mut next = Library::load(&root);
    assert!(matches!(next.resolve("spotify"), Ok(Target::Web)));
    assert!(!next.catalog(true)["android"].as_bool().unwrap());
    next.change("spotify", false).unwrap();
    assert!(Library::load(&root).resolve("spotify").is_err());
    fs::remove_file(next.path).unwrap();
    fs::remove_dir(root.join("runtime")).unwrap();
    fs::remove_dir(root).unwrap();
}
#[test]
fn emulator_choices_are_scoped_to_the_connected_session() {
    let root = std::env::temp_dir().join(crate::secret());
    fs::create_dir_all(root.join("runtime")).unwrap();
    let mut lib = Library::load(&root);
    let id = "android.com.spotify.music";
    assert!(lib.change(id, true).is_err());
    lib.set_android(Android {
        serial: "emulator-5554".to_owned(),
        apps: BTreeMap::from([(id.to_owned(), "Spotify".to_owned())]),
    });
    lib.change(id, true).unwrap();
    let Target::Native(NativeLaunch {
        cmd, android: true, ..
    }) = lib.resolve(id).unwrap()
    else {
        panic!("Expected a mirror for the selected package");
    };
    assert_eq!(
        Path::new(cmd.get_program()),
        root.join("android/scrcpy.exe")
    );
    assert!(cmd
        .get_args()
        .any(|arg| arg == "--start-app=com.spotify.music"));
    assert!(cmd.get_args().any(|arg| arg == "emulator-5554"));
    assert!(lib.resolve("android.other.package").is_err());
    lib.set_android(Android::default());
    assert!(lib.resolve(id).is_err());
    let mut restarted = Library::load(&root);
    assert!(restarted.resolve(id).is_err());
    restarted.change(id, false).unwrap();
    fs::remove_file(restarted.path).unwrap();
    fs::remove_dir(root.join("runtime")).unwrap();
    fs::remove_dir(root).unwrap();
}
#[test]
fn package_names() {
    assert!(valid_name("com.spotify.music"));
    for bad in ["", "foo..bar", "--help", "x;y", "a/b", "a b"] {
        assert!(!valid_name(bad))
    }
}

#[test]
fn catalog_ids_are_unique_and_included_apps_are_not_downloads() {
    let root = std::env::temp_dir().join(crate::secret());
    let library = Library::load(&root);
    let mut seen = BTreeSet::new();
    for item in library.listings() {
        assert!(seen.insert(item.id), "Duplicate app {}", item.id);
        assert_eq!(included(item.id), item.fixed);
        assert_eq!(library.title(item.id), Some(item.name));
        if item.fixed {
            assert!(web(item.id).is_none())
        }
    }
}
