//! The controls the screens use, built on gpui-component and styled by the
//! app [`Palette`](super::Palette). Signatures stay small so screens read the
//! same whichever toolkit is underneath.
use super::palette::ActivePalette as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::base::{Checkbox, CheckboxIndicator, CheckboxState};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::select::{SearchableVec, Select, SelectItem, SelectState};
use gpui_kit::component::{Icon, IndexPath};
use gpui_kit::{div, prelude::*, rems, App, Context, Div, ElementId, Entity, SharedString, Window};

pub use gpui_kit::assets::IconName;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Outline,
    Danger,
    /// No fill until hovered, for navigation lists.
    Ghost,
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    cx: &App,
) -> Button {
    let t = cx.palette();
    let label = label.into();
    // The default size: 32px tall with 14px text, like the body copy.
    let button = Button::new(id);
    let button = if label.is_empty() { button } else { button.label(label) };
    // Bold-bordered styles outline every filled button and cast a hard
    // shadow. Ghost buttons have no fill, so a shadow would show through.
    let button = if variant == ButtonVariant::Ghost {
        button
    } else if t.bold_borders() {
        button.border(t.border_width).border_color(t.card_border).shadow(t.control_shadow())
    } else {
        button.shadow(t.control_shadow())
    };
    match variant {
        ButtonVariant::Primary => button.primary(),
        ButtonVariant::Secondary => button.secondary(),
        ButtonVariant::Outline => button.outline(),
        ButtonVariant::Danger => button.danger(),
        ButtonVariant::Ghost => button.ghost(),
    }
}

/// An icon-only button; `label` is its tooltip.
pub fn icon_button(
    id: impl Into<ElementId>,
    name: IconName,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    cx: &App,
) -> Button {
    button(id, "", variant, cx).icon(icon(name)).tooltip(label)
}

pub fn icon(name: IconName) -> Icon {
    Icon::new(name)
}

pub fn input(id: impl Into<ElementId>, state: &Entity<InputState>, _window: &Window, _cx: &mut App) -> Input {
    Input::new(state).id(id)
}

pub use gpui_kit::component::Disableable;

/// A checkbox with a "some selected" state, for select-all boxes.
pub fn checkbox(id: impl Into<ElementId>, label: impl Into<SharedString>, state: CheckboxState, cx: &App) -> Checkbox {
    let t = cx.palette();
    let (radius, _) = t.corner_radius(cx);
    let label = label.into();
    let on = state != CheckboxState::Unchecked;
    Checkbox::new(id)
        .state(state)
        .accessibility_label(label.clone())
        .flex()
        .self_start()
        .items_center()
        .gap(rems(0.5))
        .min_h(rems(1.75))
        .text_color(t.foreground)
        .child(
            CheckboxIndicator::new()
                .state(state)
                .size(rems(1.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius.min(gpui_kit::px(4.)))
                .border_1()
                .border_color(if on { t.accent } else { t.border })
                .bg(if on { t.accent } else { t.background })
                .text_color(t.on_accent)
                .when(on, |indicator| {
                    indicator.child(
                        icon(if state == CheckboxState::Checked { IconName::Check } else { IconName::Minus })
                            .size(rems(0.75)),
                    )
                }),
        )
        .when(!label.is_empty(), |c| c.child(label))
        .styles(|s| s.disabled(|s| s.opacity(0.45)))
}

// ── select ──────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceItem {
    pub value: SharedString,
    pub label: SharedString,
}

impl ChoiceItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { value: value.into(), label: label.into() }
    }
}

impl SelectItem for ChoiceItem {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }
}

/// Selection state for a [`select`]. Observe it for changes.
pub type ChoiceState = SelectState<Vec<ChoiceItem>>;

/// The calls the screens make on a [`ChoiceState`].
pub trait ChoiceStateExt {
    fn choices(items: Vec<ChoiceItem>, selected: Option<usize>, window: &mut Window, cx: &mut Context<Self>) -> Self
    where
        Self: Sized;
    fn set_selected(&mut self, index: Option<usize>, window: &mut Window, cx: &mut Context<Self>)
    where
        Self: Sized;
}

impl ChoiceStateExt for ChoiceState {
    fn choices(items: Vec<ChoiceItem>, selected: Option<usize>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        SelectState::new(items, selected.map(IndexPath::new), window, cx)
    }

    fn set_selected(&mut self, index: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        self.set_selected_index(index.map(IndexPath::new), window, cx);
        // Setting the index directly does not notify; observers expect it to.
        cx.notify();
    }
}

pub fn select(id: impl Into<ElementId>, state: &Entity<ChoiceState>, _window: &mut Window, _cx: &mut App) -> Select<Vec<ChoiceItem>> {
    Select::new(state).id(id)
}

/// Selection state for a long list the user can type to filter, such as fonts.
pub type FontChoiceState = SelectState<SearchableVec<ChoiceItem>>;

/// A filterable choice of `(value, label)` items, starting on `selected`.
pub fn font_choice<V: 'static>(
    items: Vec<(String, String)>,
    selected: &str,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<FontChoiceState> {
    let index = items.iter().position(|(v, _)| v == selected);
    let items: Vec<ChoiceItem> = items.into_iter().map(|(v, l)| ChoiceItem::new(v, l)).collect();
    cx.new(|cx| SelectState::new(SearchableVec::from(items), index.map(IndexPath::new), window, cx).searchable(true))
}

pub fn searchable_select(
    id: impl Into<ElementId>,
    state: &Entity<FontChoiceState>,
    _window: &mut Window,
    _cx: &mut App,
) -> Select<SearchableVec<ChoiceItem>> {
    Select::new(state).id(id)
}

// ── surfaces ────────────────────────────────────────────────────────

/// The border, corners, shadow and fill every card shares.
fn card(cx: &App) -> Div {
    let t = cx.palette();
    let (_, radius_lg) = t.corner_radius(cx);
    div()
        .border(t.border_width)
        .border_color(t.card_edge())
        .rounded(radius_lg)
        .shadow(t.card_shadow())
        .bg(t.surface)
}

/// A titled card: surface fill, the style's border, 24px padding.
pub fn panel(title: impl Into<SharedString>, cx: &App) -> Div {
    let t = cx.palette();
    let title = title.into();
    card(cx)
        .flex()
        .flex_col()
        .min_w_0()
        .gap(rems(1.))
        .p(rems(1.5))
        .when(!title.is_empty(), |d| {
            d.child(
                div()
                    .text_size(rems(1.))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(t.bright)
                    .child(title),
            )
        })
}

// ── tables ──────────────────────────────────────────────────────────

/// The card a table sits in.
pub fn table_frame(cx: &App) -> Div {
    card(cx).flex().flex_col().overflow_hidden()
}

/// The column-heading row: 40px, 13px semibold, muted.
pub fn table_head(cx: &App) -> Div {
    let t = cx.palette();
    div()
        .flex()
        .items_center()
        .h(rems(2.5))
        .flex_shrink_0()
        .text_size(rems(0.8125))
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(t.secondary)
}

/// A body row: at least 44px, a hairline above, a faint fill on hover.
pub fn table_row(cx: &App) -> Div {
    let t = cx.palette();
    let hover = t.foreground.opacity(0.04);
    div()
        .flex()
        .items_center()
        .min_h(rems(2.75))
        .py(rems(0.25))
        .flex_shrink_0()
        .border_t_1()
        .border_color(t.divider())
        .hover(move |st| st.bg(hover))
}

pub fn separator(cx: &App) -> Div {
    div().w_full().h(rems(0.0625)).flex_shrink_0().bg(cx.palette().divider())
}

/// A keyboard shortcut label such as "Ctrl+K".
pub fn keycap(key: impl Into<SharedString>, cx: &App) -> Div {
    let t = cx.palette();
    let (radius, _) = t.corner_radius(cx);
    div()
        .flex_shrink_0()
        .px(rems(0.375))
        .py(rems(0.0625))
        .border_1()
        .border_color(t.border)
        .rounded(radius)
        .font_family(t.mono_font.clone())
        .text_size(rems(0.75))
        .text_color(t.secondary)
        .child(key.into())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Neutral,
    Error,
}

pub fn alert(message: impl Into<SharedString>, status: Status, cx: &App) -> Div {
    let t = cx.palette();
    let (radius, _) = t.corner_radius(cx);
    let color = match status {
        Status::Neutral => t.foreground,
        Status::Error => t.danger,
    };
    div()
        .px(rems(1.))
        .py(rems(0.75))
        .border_1()
        .border_color(color)
        .rounded(radius)
        .bg(color.opacity(0.08))
        .text_color(color)
        .child(message.into())
}

/// A centred title and hint for a screen with nothing to show yet.
pub fn empty_state(title: impl Into<SharedString>, description: impl Into<SharedString>, cx: &App) -> Div {
    let t = cx.palette();
    div()
        .flex()
        .flex_col()
        .gap(rems(0.375))
        .p(rems(1.))
        .child(div().font_weight(gpui_kit::FontWeight::BOLD).text_color(t.foreground).child(title.into()))
        .child(div().text_color(t.secondary).child(description.into()))
}
