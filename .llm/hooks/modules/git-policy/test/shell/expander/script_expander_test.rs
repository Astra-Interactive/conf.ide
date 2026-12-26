use crate::model::{HomeDirectory, Inspection, Script};
use crate::shell::expander::ScriptExpander;

#[test]
fn given_plain_push_when_expanded_then_is_alone() {
    let home = HomeDirectory {
        path: Some("/home/dev".to_owned()),
        user: Some("dev".to_owned()),
    };
    let expander = ScriptExpander::new(home);
    let script = Script {
        text: "git push -u origin feat/x".to_owned(),
        directory: "/work".to_owned(),
        level: 0,
    };
    let inspections = expander.expand_script(&script, &script.text).unwrap();
    assert_eq!(inspections.len(), 1);
    let Inspection::Command(inv) = &inspections[0] else {
        panic!("expected command inspection");
    };
    assert!(inv.is_alone);
    assert_eq!(inv.directory, "/work");
}

#[test]
fn given_cd_and_push_when_expanded_then_is_alone_with_directory() {
    let home = HomeDirectory {
        path: Some("/home/dev".to_owned()),
        user: Some("dev".to_owned()),
    };
    let expander = ScriptExpander::new(home);
    let script = Script {
        text: "cd /abs/dir && git push -u origin feat/x".to_owned(),
        directory: "/work".to_owned(),
        level: 0,
    };
    let inspections = expander.expand_script(&script, &script.text).unwrap();
    assert_eq!(inspections.len(), 1);
    let Inspection::Command(inv) = &inspections[0] else {
        panic!("expected command inspection");
    };
    assert!(inv.is_alone);
    assert_eq!(inv.directory, "/abs/dir");
}

#[test]
fn given_relative_sub_cd_when_expanded_then_resolves_directory() {
    let home = HomeDirectory {
        path: Some("/home/dev".to_owned()),
        user: Some("dev".to_owned()),
    };
    let expander = ScriptExpander::new(home);
    let script = Script {
        text: "cd ./sub && git push -u origin feat/x".to_owned(),
        directory: "/work".to_owned(),
        level: 0,
    };
    let inspections = expander.expand_script(&script, &script.text).unwrap();
    let Inspection::Command(inv) = &inspections[0] else {
        panic!("expected command inspection");
    };
    assert!(inv.is_alone);
    assert_eq!(inv.directory, "/work/./sub");
}

#[test]
fn given_parent_segment_cd_when_expanded_then_is_not_alone() {
    let home = HomeDirectory {
        path: Some("/home/dev".to_owned()),
        user: Some("dev".to_owned()),
    };
    let expander = ScriptExpander::new(home);
    let scripts = vec![
        "cd ../sibling && git push -u origin feat/x",
        "cd /abs/link/../repo && git push -u origin feat/x",
    ];
    for text in scripts {
        let script = Script {
            text: text.to_owned(),
            directory: "/work".to_owned(),
            level: 0,
        };
        let inspections = expander.expand_script(&script, &script.text).unwrap();
        let push_inspection = inspections.iter().find(|insp| {
            let Inspection::Command(inv) = insp else {
                return false;
            };
            inv.words.iter().any(|word| word == "push")
        });
        let Some(Inspection::Command(inv)) = push_inspection else {
            panic!("expected push command inspection for: {text}");
        };
        assert!(!inv.is_alone, "expected is_alone == false for: {text}");
    }
}

#[test]
fn given_trailing_newline_push_when_expanded_then_is_alone() {
    let home = HomeDirectory {
        path: Some("/home/dev".to_owned()),
        user: Some("dev".to_owned()),
    };
    let expander = ScriptExpander::new(home);
    let script = Script {
        text: "git push -u origin feat/x\n".to_owned(),
        directory: "/work".to_owned(),
        level: 0,
    };
    let inspections = expander.expand_script(&script, &script.text).unwrap();
    let Inspection::Command(inv) = &inspections[0] else {
        panic!("expected command inspection");
    };
    assert!(inv.is_alone);
}

#[test]
fn given_cd_and_trailing_newline_push_when_expanded_then_is_alone() {
    let home = HomeDirectory {
        path: Some("/home/dev".to_owned()),
        user: Some("dev".to_owned()),
    };
    let expander = ScriptExpander::new(home);
    let script = Script {
        text: "cd /abs/dir && git push -u origin feat/x\n".to_owned(),
        directory: "/work".to_owned(),
        level: 0,
    };
    let inspections = expander.expand_script(&script, &script.text).unwrap();
    let Inspection::Command(inv) = &inspections[0] else {
        panic!("expected command inspection");
    };
    assert!(inv.is_alone);
    assert_eq!(inv.directory, "/abs/dir");
}

#[test]
fn given_unsafe_cd_variants_when_expanded_then_is_not_alone() {
    let home = HomeDirectory {
        path: Some("/home/dev".to_owned()),
        user: Some("dev".to_owned()),
    };
    let expander = ScriptExpander::new(home);
    let unsafe_variants = vec![
        "cd - && git push -u origin feat/x",
        "cd subdir && git push -u origin feat/x",
        "/usr/bin/cd /abs/dir && git push -u origin feat/x",
        "cd $DIR && git push -u origin feat/x",
        "cd /abs/dir >/tmp/x && git push -u origin feat/x",
        "cd /abs/dir>/tmp/out && git push -u origin feat/x",
        "cd /abs/dir</tmp/in && git push -u origin feat/x",
        "cd /abs/dir&>/tmp/out && git push -u origin feat/x",
        "cd /tmp/work\\ && git push -u origin feat/x",
        "FOO=1 cd /abs/dir && git push -u origin feat/x",
        "env cd /abs/dir && git push -u origin feat/x",
        "cd /abs/dir <<< hi && git push -u origin feat/x",
        "(cd /abs/dir) && git push -u origin feat/x",
        "cd /abs/dir; git push -u origin feat/x",
        "cd /abs/dir || git push -u origin feat/x",
        "cd /abs/dir & git push -u origin feat/x",
        "cd /abs/dir\ngit push -u origin feat/x",
        "cd /abs/dir && echo hi && git push -u origin feat/x",
        "cd /abs/dir && git push -u origin feat/x;",
        "cd /abs/dir && git push -u origin feat/x >/tmp/x",
        "cd /abs/dir && git push -u origin feat/x <<< hi",
        "git push -u origin feat/x >/tmp/x",
        "git push -u origin main>/dev/null",
        "cd /abs/dir && git push -u origin feat/x;\n",
        "git push -u origin feat/x &\n",
    ];

    for text in unsafe_variants {
        let script = Script {
            text: text.to_owned(),
            directory: "/work".to_owned(),
            level: 0,
        };
        let inspections = expander.expand_script(&script, &script.text).unwrap();
        let push_inspection = inspections.iter().find(|insp| {
            let Inspection::Command(inv) = insp else {
                return false;
            };
            inv.words.iter().any(|word| word == "push")
        });
        let Some(Inspection::Command(inv)) = push_inspection else {
            panic!("expected push command inspection for: {text}");
        };
        assert!(!inv.is_alone, "expected is_alone == false for: {text}");
    }
}
