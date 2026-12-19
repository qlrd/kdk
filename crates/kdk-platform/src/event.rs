/// A user input event, mirroring krux's input model
/// (`BUTTON_ENTER`, `BUTTON_PAGE`, `BUTTON_PAGE_PREV`, `BUTTON_TOUCH`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Confirm the current selection.
    Enter,

    /// Move to the next item.
    Page,

    /// Move to the previous item.
    PagePrev,

    /// Touch at display coordinates. Fields: `(x, y)` in pixels.
    Touch(u16, u16),

    /// Swipe gesture on a touch display.
    Swipe(Swipe),
}

/// Direction of a [`Event::Swipe`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swipe {
    /// Finger moved left.
    Left,

    /// Finger moved right.
    Right,

    /// Finger moved up.
    Up,

    /// Finger moved down.
    Down,
}
