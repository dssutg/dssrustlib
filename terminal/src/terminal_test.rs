//!

use crate::*;

#[test]
fn test_environment_color_rules() {
    assert!(
        environment_color_from(Some("truecolor"), None) == Color_Depth::True_Color,
        "COLORTERM=truecolor should report true color"
    );
    assert!(
        environment_color_from(Some("24bit"), None) == Color_Depth::True_Color,
        "COLORTERM=24bit should report true color"
    );
    assert!(
        environment_color_from(None, Some("xterm-truecolor")) == Color_Depth::True_Color,
        "TERM=*-truecolor should report true color"
    );
    assert!(
        environment_color_from(None, Some("xterm-256color")) == Color_Depth::Eight_Bit,
        "TERM=*-256color should report 8-bit color"
    );
    assert!(
        environment_color_from(None, Some("xterm-16color")) == Color_Depth::Four_Bit,
        "TERM=*-16color should report 4-bit color"
    );
    assert!(
        environment_color_from(None, Some("xterm")) == Color_Depth::Three_Bit,
        "TERM=xterm should report 3-bit color"
    );
    assert!(
        environment_color_from(None, Some("dumb")) == Color_Depth::None,
        "TERM=dumb should report no color"
    );
    assert!(
        environment_color_from(None, None) == Color_Depth::None,
        "missing environment should report no color"
    );
    assert!(is_dumb_from_term(Some("dumb")), "TERM=dumb should be dumb");
    assert!(
        !is_dumb_from_term(Some("xterm")),
        "TERM=xterm should not be dumb"
    );
    assert!(!is_dumb_from_term(None), "missing TERM should not be dumb");
    return;
}

#[test]
fn test_is_terminal_on_regular_file() {
    #[cfg(unix)]
    {
        let file = match std::fs::File::open("/dev/null") {
            Ok(value) => value,
            Err(_) => panic!("failed to open /dev/null"),
        };
        assert!(
            !is_terminal(&file),
            "a regular file should not be reported as a terminal"
        );
    }
    #[cfg(windows)]
    {
        let file = match std::fs::File::open("NUL") {
            Ok(value) => value,
            Err(_) => panic!("failed to open NUL"),
        };
        assert!(
            !is_terminal(&file),
            "a regular file should not be reported as a terminal"
        );
    }
    return;
}

fn test_termination_handler(user_data: usize) -> bool {
    return user_data == 42;
}

#[test]
fn test_set_termination_handler_registration() {
    let first = set_termination_handler(Some(test_termination_handler), 42);
    let second = set_termination_handler(Some(test_termination_handler), 7);
    let cleared = set_termination_handler(None, 0);
    let cleared_again = set_termination_handler(None, 0);
    assert!(first, "first registration should succeed");
    assert!(!second, "second registration while active should fail");
    assert!(cleared, "clearing an active handler should succeed");
    assert!(
        cleared_again,
        "clearing when no handler is active should succeed"
    );
    return;
}
