//!

use crate::*;

#[test]
fn test_sgr_and_color_buffer_overloads() {
    let mut sgr_buf_storage = [0u8; CURSOR_SEQUENCE_BUF_MAX];
    assert!(
        sgr(FG_RED) == "\x1b[31m",
        "sgr(FG_RED): got {:?}, want {:?}",
        sgr(FG_RED),
        "\x1b[31m"
    );
    assert!(
        sgr_buf(&mut sgr_buf_storage, FG_RED) == "\x1b[31m",
        "sgr_buf(FG_RED): got {:?}, want {:?}",
        sgr_buf(&mut sgr_buf_storage, FG_RED),
        "\x1b[31m"
    );

    let mut color_buf_storage = [0u8; 32];
    assert!(
        color("warning", FG_YELLOW) == "\x1b[33mwarning\x1b[0m",
        "color(warning): got {:?}, want {:?}",
        color("warning", FG_YELLOW),
        "\x1b[33mwarning\x1b[0m"
    );
    assert!(
        color_buf(&mut color_buf_storage, "warning", FG_YELLOW) == "\x1b[33mwarning\x1b[0m",
        "color_buf(warning): got {:?}, want {:?}",
        color_buf(&mut color_buf_storage, "warning", FG_YELLOW),
        "\x1b[33mwarning\x1b[0m"
    );
    assert!(
        color(42, FG_GREEN) == "\x1b[32m42\x1b[0m",
        "color(42): got {:?}, want {:?}",
        color(42, FG_GREEN),
        "\x1b[32m42\x1b[0m"
    );
    assert!(
        color_buf(&mut color_buf_storage, 42, FG_GREEN) == "\x1b[32m42\x1b[0m",
        "color_buf(42): got {:?}, want {:?}",
        color_buf(&mut color_buf_storage, 42, FG_GREEN),
        "\x1b[32m42\x1b[0m"
    );
    return;
}

#[test]
fn test_cursor_movement_buffer_overloads() {
    let mut buf = [0u8; CURSOR_SEQUENCE_BUF_MAX];
    assert!(
        move_cursor(12, 4) == "\x1b[12;4H",
        "move_cursor(12, 4): got {:?}, want {:?}",
        move_cursor(12, 4),
        "\x1b[12;4H"
    );
    assert!(
        move_cursor_buf(&mut buf, 12, 4) == "\x1b[12;4H",
        "move_cursor_buf(12, 4): got {:?}, want {:?}",
        move_cursor_buf(&mut buf, 12, 4),
        "\x1b[12;4H"
    );
    assert!(
        move_cursor_up(3) == "\x1b[3A",
        "move_cursor_up(3): got {:?}, want {:?}",
        move_cursor_up(3),
        "\x1b[3A"
    );
    assert!(
        move_cursor_up_buf(&mut buf, 3) == "\x1b[3A",
        "move_cursor_up_buf(3): got {:?}, want {:?}",
        move_cursor_up_buf(&mut buf, 3),
        "\x1b[3A"
    );
    assert!(
        move_cursor_down_buf(&mut buf, 1) == "\x1b[1B",
        "move_cursor_down_buf(1): got {:?}, want {:?}",
        move_cursor_down_buf(&mut buf, 1),
        "\x1b[1B"
    );
    assert!(
        move_cursor_forward_buf(&mut buf, 5) == "\x1b[5C",
        "move_cursor_forward_buf(5): got {:?}, want {:?}",
        move_cursor_forward_buf(&mut buf, 5),
        "\x1b[5C"
    );
    assert!(
        move_cursor_backward_buf(&mut buf, 2) == "\x1b[2D",
        "move_cursor_backward_buf(2): got {:?}, want {:?}",
        move_cursor_backward_buf(&mut buf, 2),
        "\x1b[2D"
    );
    assert!(
        move_cursor_previous_line_buf(&mut buf, 4) == "\x1b[4F",
        "move_cursor_previous_line_buf(4): got {:?}, want {:?}",
        move_cursor_previous_line_buf(&mut buf, 4),
        "\x1b[4F"
    );
    return;
}
