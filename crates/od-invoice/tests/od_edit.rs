//! What `od-edit` refuses before it opens anything.

use std::process::Command;

/// A recording that is there stays whole when the actions cannot be read, or
/// when what is asked for records nothing. No database is reached.
#[test]
fn a_recording_is_not_emptied_by_what_is_refused() {
    let folder = std::env::temp_dir().join(format!("od-edit-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let (actions, recording) = (folder.join("actions"), folder.join("recording"));
    let refused = |text: &str, flags: &[&str], says: &str| {
        std::fs::write(&actions, text).unwrap();
        std::fs::write(&recording, "kept").unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_od-edit"));
        command.args(flags).arg("--record").arg(&recording);
        command
            .args(["host=/nowhere user=nobody", "1", "12"])
            .arg(&actions);
        let done = command.output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr).into_owned();
        assert!(!done.status.success() && said.contains(says), "{said}");
        assert_eq!(std::fs::read_to_string(&recording).unwrap(), "kept");
    };
    refused("[\"post\", [1]]\nnot json\n", &[], "not json");
    refused("[\"nothing like it\", [1]]\n", &[], "no action");
    refused("[\"is_receipt\", [1]]\n", &["--ask"], "records nothing");
    std::fs::remove_dir_all(&folder).unwrap();
}
