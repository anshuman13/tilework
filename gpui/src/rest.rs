// The moment after one question took the place of another, in which nothing answers it.
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use gpui_kit::*;

// Longer than the pause in a double click.
const REST: Duration = Duration::from_millis(500);

/// Holds the buttons of a card for half a second after it took the place of another one, so that the second press of a
/// double click does not answer what just came. Keep it in your view and pass what it says to
/// [`Button::disabled`](crate::Button::disabled).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// struct Page {
///     question: usize,
///     rest: Rest,
/// }
///
/// impl Render for Page {
///     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
///         let rests = self.rest.of(&format!("question-{}", self.question), cx);
///         Button::new("yes", "Yes").disabled(rests).on_click(|_, _, _| println!("yes"))
///     }
/// }
/// ```
#[derive(Debug, Default)]
pub struct Rest {
    on: RefCell<String>,
    until: Cell<Option<Instant>>,
    // Draws the buttons again once they can be used.
    wake: RefCell<Option<Task<()>>>,
}

impl Rest {
    /// Whether `card`, the one that shows now, rests. It does from when it took the place of another.
    pub fn of<T: 'static>(&self, card: &str, cx: &Context<T>) -> bool {
        if *self.on.borrow() != card {
            card.clone_into(&mut self.on.borrow_mut());
            self.start(cx);
        }
        self.now(cx)
    }

    /// Starts a rest, for a card that came back.
    pub fn start<T: 'static>(&self, cx: &Context<T>) {
        self.until.set(Some(cx.background_executor().now() + REST));
        let wake = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            // The view may be gone.
            let _ = this.update(cx, |_, cx| cx.notify());
        });
        *self.wake.borrow_mut() = Some(wake);
    }

    /// Whether it rests now, for a key that answers too.
    pub fn now(&self, cx: &App) -> bool {
        self.until.get().is_some_and(|t| cx.background_executor().now() < t)
    }
}
