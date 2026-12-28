use super::shell::Shell;
use super::widgets::{element_tile, TileDetail};
use super::{View, TogglePalette, ToggleSidebar};
use gpui_kit::{div, prelude::*, rems, Context, Div, SharedString};
use super::kit::{button, icon, keycap, ActivePalette as _, ButtonVariant, IconName};

fn item(
    id: impl Into<SharedString>,
    icon_name: IconName,
    label: &'static str,
    shortcut: &'static str,
    active: bool,
    collapsed: bool,
    cx: &mut Context<Shell>,
) -> gpui_kit::component::button::Button {
    let id: SharedString = id.into();
    let t = cx.palette().clone();
    // COSMIC-style navigation: a soft highlight on the current page, no fill
    // on the others.
    let variant = if active {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Ghost
    };
    button(id, "", variant, cx)
        .accessibility_label(label)
        .w_full()
        .justify_start()
        .child(icon(icon_name).size(rems(1.)))
        .when(!collapsed, |b| {
            // Wide fonts truncate the label; the shortcut always fits.
            b.child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().child(label))
                .child(div().flex_shrink_0().text_color(t.secondary).child(keycap(shortcut, cx)))
        })
}

pub fn sidebar(shell: &Shell, cx: &mut Context<Shell>) -> Div {
    let t = cx.palette().clone();
    let collapsed = shell.collapsed();
    let current = shell.view();

    let mut nav = Vec::new();
    for view in View::ALL {
        nav.push(
            item(
                format!("nav-{}", view.label()),
                view.icon(),
                view.label(),
                view.shortcut(),
                current == view,
                collapsed,
                cx,
            )
            .on_click(cx.listener(move |this, _, window, cx| this.navigate(view, window, cx))),
        );
    }

    let command = item(
        "nav-command",
        IconName::Command,
        "Command",
        "Ctrl+K",
        false,
        collapsed,
        cx,
    )
    .on_click(cx.listener(|_, _, window, cx| {
        window.dispatch_action(Box::new(TogglePalette), cx);
    }));

    let collapse = item(
        "nav-collapse",
        if collapsed {
            IconName::PanelLeftOpen
        } else {
            IconName::PanelLeftClose
        },
        "Collapse",
        "Ctrl+B",
        false,
        collapsed,
        cx,
    )
    .on_click(cx.listener(|_, _, window, cx| {
        window.dispatch_action(Box::new(ToggleSidebar), cx);
    }));

    div()
        .debug_selector(|| "sidebar".into())
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w(if collapsed { rems(3.5) } else { rems(14.5) })
        .h_full()
        .gap(rems(0.125))
        .p(rems(0.5))
        .border_r_1()
        .border_color(t.divider())
        .bg(t.surface)
        .font_family(t.font.clone())
        .text_size(rems(0.875))
        .text_color(t.foreground)
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.625))
                .py(rems(0.5))
                .when(collapsed, |row| row.justify_center())
                .child(if collapsed {
                    element_tile(2.25, TileDetail::Compact, cx)
                } else {
                    element_tile(3.25, TileDetail::Named, cx)
                })
                .when(!collapsed, |row| {
                    row.child(
                        div()
                            .child(div().text_size(rems(0.9375)).font_weight(gpui_kit::FontWeight::BOLD).text_color(t.foreground).child("Chelete"))
                            .child(div().text_color(t.secondary).child("Personal finance")),
                    )
                }),
        )
        .children(nav)
        .child(div().flex_1())
        .child(command)
        .child(div().h(rems(0.0625)).bg(t.border))
        .child(collapse)
}
