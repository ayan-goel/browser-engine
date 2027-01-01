use super::*;
use crate::css::{InlinePolicy, compute_with_policy};
use crate::html::parse;

#[test]
fn setup_uses_one_pass_over_current_computed_values() {
    let source = b"<style>i{display:inline-block;width:50%}c{display:table-cell}</style>\
        <i>fixed</i><c>C</c><a style='display:run-in flow-root;white-space:discard-inner'> A </a>";
    let doc = parse([source.as_slice()], None).unwrap();
    for bits in [0, 3, 1, 2, 0] {
        let policy = InlinePolicy {
            block_elements: bits & 1 != 0,
            block_attributes: bits & 2 != 0,
            ..Default::default()
        };
        let styles = compute_with_policy(&doc, &|_| None, policy);
        // The percentage width needs cell sizing but cannot by itself
        // trigger the document's auto-width pass.
        let mut visits = 0;
        let setup = Preflight::inspect(styles.values().inspect(|_| visits += 1));
        assert_eq!(visits, styles.len());
        assert_eq!(setup.trim, !policy.block_attributes);
        assert_eq!(setup.tables, !policy.block_elements);
        assert_eq!(setup.atoms, bits != 3);
        assert_eq!(setup.document_probe, !policy.block_attributes);
        assert_eq!(setup.plan, bits != 3);
    }
}

#[test]
fn each_source_order_role_can_trigger_the_plan_alone() {
    for (display, expected) in [
        (Display::RunInRuby, true),
        (Display::RunInListItem, true),
        (Display::TableRowGroup, true),
        (Display::InlineBlock, true),
        (Display::InlineFlowRootListItem, true),
        (Display::BlockRuby, false),
        (Display::FlowRootListItem, false),
        (Display::Contents, false),
    ] {
        let mut style = Computed::default();
        style.display = display;
        let setup = Preflight::inspect(std::iter::once(&style));
        assert_eq!(setup.plan, expected, "{display:?}");
    }
}

#[test]
fn grid_tracks_need_intrinsic_measurement_but_tables_supply_their_own() {
    for (display, table) in [
        (Display::Table, true),
        (Display::InlineTable, true),
        (Display::RunInTable, true),
        (Display::Flex, false),
        (Display::InlineFlex, false),
        (Display::RunInFlex, false),
        (Display::Grid, false),
        (Display::InlineGrid, false),
        (Display::RunInGrid, false),
    ] {
        let mut style = Computed::default();
        style.display = display;
        let setup = Preflight::inspect(std::iter::once(&style));
        assert!(setup.plan);
        assert_eq!(setup.tables, table);
        assert_eq!(setup.atoms, !table);
        assert_eq!(setup.document_probe, !table);
    }
}
