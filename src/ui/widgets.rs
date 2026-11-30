//! Small building blocks shared by the screens: page headers, form fields,
//! modals, inputs and choice lists.
use gpui_kit::base::input::InputState;
use gpui_kit::{px, 
    div, prelude::*, rems, App, Context, Div, Entity, FontWeight, IntoElement, MouseButton,
    MouseDownEvent, SharedString, Window,
};
use super::kit::{ActivePalette as _, ChoiceItem, ChoiceState, ChoiceStateExt as _};

/// Emitted by screens and forms so the shell can show a toast.
#[derive(Clone, Debug)]
pub enum ScreenEvent {
    Toast { message: String, ok: bool },
}

impl ScreenEvent {
    pub fn ok(message: impl Into<String>) -> Self {
        Self::Toast { message: message.into(), ok: true }
    }
    pub fn error(message: impl Into<String>) -> Self {
        Self::Toast { message: message.into(), ok: false }
    }
}

pub fn page_header(title: &str, actions: impl IntoElement, cx: &App) -> Div {
    let t = cx.palette();
    div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .debug_selector(|| "page-title".into())
                .text_size(rems(1.75))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.bright)
                .child(title.to_string()),
        )
        .child(div().flex().gap(rems(0.5)).child(actions))
}

pub fn field(label: &str, body: impl IntoElement, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(rems(0.375))
        .child(div().text_size(rems(0.8125)).font_weight(FontWeight::MEDIUM).text_color(cx.palette().secondary).child(label.to_string()))
        .child(body)
}

/// A centered dialog over a dimmed, click-to-dismiss backdrop. Place it as the
/// last child of a `relative` container.
pub fn modal(
    title: &str,
    body: impl IntoElement,
    on_dismiss: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> gpui_kit::Stateful<Div> {
    modal_sized(26., title, body, on_dismiss, cx)
}

/// Like [`modal`] with an explicit width in rems.
pub fn modal_sized(
    width: f32,
    title: &str,
    body: impl IntoElement,
    on_dismiss: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> gpui_kit::Stateful<Div> {
    let t = cx.palette();
    let (_, radius_lg) = t.corner_radius(cx);
    // Dialogs round a little more than cards, and stay square when asked.
    let dialog_radius = if radius_lg > px(0.) { radius_lg + px(4.) } else { radius_lg };
    div()
        .id("modal-backdrop")
        .key_context(super::MODAL_CONTEXT)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .justify_center()
        .items_center()
        .bg(gpui_kit::black().opacity(0.4))
        .occlude()
        .on_mouse_down(MouseButton::Left, on_dismiss)
        .child(
            div()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .w(rems(width))
                .max_w_full()
                .max_h_full()
                .flex()
                .flex_col()
                .gap(rems(1.))
                .p(rems(1.5))
                .border_1()
                .border_color(t.divider())
                .rounded(dialog_radius)
                .shadow(vec![gpui_kit::BoxShadow {
                    color: gpui_kit::black().opacity(0.24),
                    offset: gpui_kit::point(px(0.), px(8.)),
                    blur_radius: px(24.),
                    spread_radius: px(0.),
                    inset: false,
                }])
                .bg(t.solid)
                .font_family(t.font.clone())
                .text_size(rems(0.875))
                .text_color(t.foreground)
                .child(
                    div()
                        .text_size(rems(1.125))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.bright)
                        .child(title.to_string()),
                )
                .child(body),
        )
}

pub fn text_input<V: 'static>(
    placeholder: &str,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<InputState> {
    let placeholder = placeholder.to_string();
    cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
}

pub fn text_input_with<V: 'static>(
    placeholder: &str,
    value: &str,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<InputState> {
    let placeholder = placeholder.to_string();
    let value = value.to_string();
    cx.new(|cx| InputState::new(window, cx).placeholder(placeholder).default_value(value))
}

pub fn text_of(input: &Entity<InputState>, cx: &App) -> String {
    input.read(cx).value().trim().to_string()
}

/// A select over `(value, label)` pairs with `default` pre-selected when it is
/// one of the values.
pub fn choice<V: 'static>(
    items: Vec<(String, String)>,
    default: Option<&str>,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<ChoiceState> {
    let selected = default.and_then(|d| items.iter().position(|(v, _)| v == d));
    let items: Vec<ChoiceItem> = items
        .into_iter()
        .map(|(v, l)| ChoiceItem::new(SharedString::from(v), SharedString::from(l)))
        .collect();
    cx.new(|cx| ChoiceState::choices(items, selected, window, cx))
}

pub fn choice_value(state: &Entity<ChoiceState>, cx: &App) -> Option<String> {
    state.read(cx).selected_value().map(|v| v.to_string())
}

/// The standard account types, in the order the web UI listed them.
pub fn account_type_options() -> Vec<(String, String)> {
    [
        ("cash", "Cash"),
        ("bank", "Bank"),
        ("savings", "Savings"),
        ("credit_card", "Credit Card"),
        ("mobile_money", "Mobile Money"),
        ("investment", "Investment"),
        ("other", "Other"),
    ]
    .into_iter()
    .map(|(v, l)| (v.to_string(), l.to_string()))
    .collect()
}

// ── lists ───────────────────────────────────────────────────────────

use chelete_lib::paging::{Pager, PER_PAGE_OPTIONS};
use gpui_kit::base::CheckboxState;
use gpui_kit::{ClickEvent, EventEmitter};
use gpui_kit::base::Checkbox;
use super::kit::{button, checkbox, select, ButtonVariant, Disableable as _};

pub fn check(
    id: impl Into<gpui_kit::ElementId>,
    label: &str,
    state: CheckboxState,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Checkbox {
    checkbox(id, label.to_string(), state, cx)
        .on_change(move |_, _: &ClickEvent, window, cx| on_toggle(window, cx))
}

pub fn per_page_choice<V: 'static>(current: usize, window: &mut Window, cx: &mut Context<V>) -> Entity<ChoiceState> {
    choice(
        PER_PAGE_OPTIONS.iter().map(|n| (n.to_string(), n.to_string())).collect(),
        Some(&current.to_string()),
        window,
        cx,
    )
}

/// "Show [25] per page            Previous  1–25 of 61  Next"
pub fn pagination_bar(
    pager: Pager,
    per_page: &Entity<ChoiceState>,
    on_prev: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_next: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let t = cx.palette().clone();
    div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.5))
                .child(div().text_color(t.secondary).child("Show"))
                .child(div().w(rems(5.)).child(select("per-page", per_page, window, cx)))
                .child(div().text_color(t.secondary).child("per page")),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.75))
                .child(
                    button("page-prev", "Previous", ButtonVariant::Outline, cx)
                        .disabled(!pager.has_prev())
                        .on_click(on_prev),
                )
                .child(div().text_color(t.secondary).child(pager.label()))
                .child(
                    button("page-next", "Next", ButtonVariant::Outline, cx)
                        .disabled(!pager.has_next())
                        .on_click(on_next),
                ),
        )
}

pub fn selection_state(selected_on_page: usize, page_len: usize) -> CheckboxState {
    if page_len > 0 && selected_on_page == page_len {
        CheckboxState::Checked
    } else if selected_on_page > 0 {
        CheckboxState::Indeterminate
    } else {
        CheckboxState::Unchecked
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmEvent {
    Confirm,
    Cancel,
}

/// A yes/no dialog for destructive actions.
pub struct ConfirmDialog {
    title: SharedString,
    message: SharedString,
    confirm_label: SharedString,
    focus: ModalFocus,
}

impl EventEmitter<ConfirmEvent> for ConfirmDialog {}
impl ConfirmDialog {
    pub fn new(
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
        confirm_label: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self { title: title.into(), message: message.into(), confirm_label: confirm_label.into(), focus: ModalFocus::new(cx) }
    }
}

impl Render for ConfirmDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.focus.ensure(window, cx);
        let body = div()
            .flex()
            .flex_col()
            .gap(rems(1.))
            .child(div().text_color(cx.palette().secondary).child(self.message.clone()))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(rems(0.5))
                    .child(
                        button("confirm-cancel", "Cancel", ButtonVariant::Outline, cx)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(ConfirmEvent::Cancel))),
                    )
                    .child(
                        button("confirm-ok", self.confirm_label.clone(), ButtonVariant::Danger, cx)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(ConfirmEvent::Confirm))),
                    ),
            );
        modal(&self.title, body, cx.listener(|_, _, _, cx| cx.emit(ConfirmEvent::Cancel)), cx).track_focus(&self.focus.handle)
            .on_action(cx.listener(|_, _: &super::ModalCancel, _, cx| cx.emit(ConfirmEvent::Cancel)))
    }
}

pub fn plural(count: usize, singular: &str) -> String {
    if count == 1 {
        format!("{count} {singular}")
    } else {
        format!("{count} {singular}s")
    }
}

pub fn dim(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_color(cx.palette().secondary).child(text.into())
}

/// A table cell: fixed width in rems, or flexible when `None`.
pub fn cell(width: Option<f32>, child: impl IntoElement) -> Div {
    let base = div().min_w_0().px(rems(0.75));
    match width {
        Some(w) => base.w(rems(w)).flex_shrink_0().child(child),
        None => base.flex_1().child(child),
    }
}

/// Previous / range / Next, for lists with a fixed page size.
pub fn simple_pager(
    pager: Pager,
    on_prev: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_next: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap(rems(0.75))
        .child(button("pager-prev", "Previous", ButtonVariant::Outline, cx).disabled(!pager.has_prev()).on_click(on_prev))
        .child(dim(pager.label(), cx))
        .child(button("pager-next", "Next", ButtonVariant::Outline, cx).disabled(!pager.has_next()).on_click(on_next))
}

/// Keyboard focus for a dialog that has no text field of its own, so Escape
/// still reaches it. Call [`ModalFocus::ensure`] from `render`.
pub struct ModalFocus {
    pub handle: gpui_kit::FocusHandle,
    taken: bool,
}

impl ModalFocus {
    pub fn new<V: 'static>(cx: &mut Context<V>) -> Self {
        Self { handle: cx.focus_handle(), taken: false }
    }

    pub fn ensure<V: 'static>(&mut self, window: &mut Window, cx: &mut Context<V>) {
        if !self.taken {
            self.taken = true;
            self.handle.focus(window, cx);
        }
    }
}

/// Run `submit` when Enter is pressed in any of `inputs`.
pub fn submit_on_enter<V: 'static>(
    inputs: &[&Entity<InputState>],
    submit: fn(&mut V, &mut Context<V>),
    cx: &mut Context<V>,
) -> Vec<gpui_kit::Subscription> {
    use gpui_kit::base::input::InputEvent;
    inputs
        .iter()
        .map(|input| {
            cx.subscribe(*input, move |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    submit(this, cx);
                }
            })
        })
        .collect()
}

// ── logo ────────────────────────────────────────────────────────────

pub const ELEMENT_NUMBER: &str = "17";
pub const ELEMENT_SYMBOL: &str = "Ch";
pub const ELEMENT_NAME: &str = "Chelete";
pub const ELEMENT_MASS: &str = "35.45";

/// How much of the element tile to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileDetail {
    /// Atomic number and symbol.
    Compact,
    /// Adds the element name along the bottom.
    Named,
    /// Adds the atomic mass in the top right corner as well.
    Full,
}

/// A periodic-table tile: atomic number top left, the symbol large in the
/// middle and the name along the bottom, set in the theme's monospace font.
/// `size` is the side length in rems.
pub fn element_tile(size: f32, detail: TileDetail, cx: &App) -> Div {
    let t = cx.palette();
    let small = |factor: f32| rems((size * factor).max(0.5));
    div()
        .relative()
        .size(rems(size))
        .flex_shrink_0()
        .border_1()
        .border_color(t.accent)
        .text_color(t.accent)
        .font_family(t.mono_font.clone())
        .child(
            div()
                .absolute()
                .top(rems(size * 0.05))
                .left(rems(size * 0.09))
                .text_size(small(0.19))
                .child(ELEMENT_NUMBER),
        )
        .child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .when(detail != TileDetail::Compact, |symbol| symbol.pb(rems(size * 0.1)))
                .text_size(rems(size * 0.4))
                .font_weight(FontWeight::BOLD)
                .child(ELEMENT_SYMBOL),
        )
        .when(detail == TileDetail::Full, |tile| {
            tile.child(
                div()
                    .absolute()
                    .top(rems(size * 0.05))
                    .right(rems(size * 0.09))
                    .text_size(small(0.15))
                    .child(ELEMENT_MASS),
            )
        })
        .when(detail != TileDetail::Compact, |tile| {
            tile.child(
                div()
                    .absolute()
                    .bottom(rems(size * 0.05))
                    .w_full()
                    .flex()
                    .justify_center()
                    .text_size(small(0.15))
                    .child(ELEMENT_NAME),
            )
        })
}

#[cfg(test)]
mod logo_tests {
    use super::*;

    #[test]
    fn the_tile_reads_17_ch_chelete() {
        assert_eq!(ELEMENT_NUMBER, "17");
        assert_eq!(ELEMENT_SYMBOL, "Ch");
        assert_eq!(ELEMENT_NAME, "Chelete");
        assert_eq!(ELEMENT_MASS, "35.45");
    }
}
