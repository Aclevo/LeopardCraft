//! Menu-bar pointer behaviour: hover switches menus, a click closes them.
//!
//! egui 0.37 opens a menu-bar menu when the pointer enters its title, switches
//! to a sibling when the pointer moves there, and dismisses the bar when the
//! title of an open menu is clicked. That last rule also means a click cannot
//! switch between menus: a click on a sibling title closes the bar instead of
//! opening the sibling. `InputHarness::open_menu` depends on this (it hovers
//! instead of clicking whenever a menu is already open), so these tests pin it,
//! and a dependency bump that changes it fails here rather than in an unrelated
//! enablement test.

use super::*;

fn shell_harness(label: &str) -> (InputHarness, TestRoot) {
    InputHarness::new(label, Surface::Shell, Vec2::new(1400.0, 1000.0))
}

#[test]
fn hovering_a_sibling_title_switches_the_open_menu() {
    let (mut harness, _root) = shell_harness("menus-hover-switch");
    harness.open_menu("menu:Objects");
    assert!(
        egui::Popup::is_any_open(&harness.ctx),
        "hovering a title should open its menu"
    );
    assert!(harness.menu_hit("Objects:Add Subdivision").is_some());

    let (edit, enabled) = harness.menu_item("menu:Edit");
    assert!(enabled, "the Edit title should be enabled");
    harness.hover(edit.center());
    harness.settle();

    assert!(
        egui::Popup::is_any_open(&harness.ctx),
        "the bar stays open across a hover switch"
    );
    assert!(
        harness.menu_hit("Edit:Undo").is_some(),
        "Edit's items should render after the pointer moved onto its title"
    );
    assert!(
        harness.menu_hit("Objects:Add Subdivision").is_none(),
        "Objects' items should stop rendering after the switch"
    );
}

#[test]
fn clicking_a_menu_title_closes_the_bar_instead_of_switching() {
    let (mut harness, _root) = shell_harness("menus-click-close");

    // A click on the open menu's own title closes the bar.
    harness.open_menu("menu:Objects");
    assert!(egui::Popup::is_any_open(&harness.ctx));
    let (objects, _) = harness.menu_item("menu:Objects");
    harness.click(Surface::Shell, objects.center(), egui::Modifiers::default());
    harness.settle();
    assert!(
        !egui::Popup::is_any_open(&harness.ctx),
        "a click on the open title should close the bar"
    );
    assert!(harness.menu_hit("Objects:Add Subdivision").is_none());

    // A click on a sibling title while a menu is open dismisses the bar; it
    // does not open the sibling. Switching menus is a hover gesture.
    harness.open_menu("menu:Objects");
    let (edit, enabled) = harness.menu_item("menu:Edit");
    assert!(enabled);
    harness.click(Surface::Shell, edit.center(), egui::Modifiers::default());
    harness.settle();
    assert!(
        !egui::Popup::is_any_open(&harness.ctx),
        "a click on a sibling title should dismiss the bar, not switch menus"
    );
    assert!(harness.menu_hit("Edit:Undo").is_none());

    // With the bar closed, a click on a title opens its menu again: hover only
    // switches between open menus, it does not open one by itself.
    harness.hover(Pos2::new(4.0, 600.0));
    harness.settle();
    assert!(!egui::Popup::is_any_open(&harness.ctx));
    let (edit, enabled) = harness.menu_item("menu:Edit");
    assert!(enabled);
    harness.click(Surface::Shell, edit.center(), egui::Modifiers::default());
    harness.settle();
    assert!(
        egui::Popup::is_any_open(&harness.ctx),
        "a click on a closed bar's title should open its menu"
    );
    assert!(harness.menu_hit("Edit:Undo").is_some());
    assert!(harness.menu_hit("Objects:Add Subdivision").is_none());
}
