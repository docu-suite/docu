use super::*;

#[test]
fn conditional_function_runs_before_its_result_is_tested() {
    let entry = fixture(
        "Caller",
        "Sub Entry()\nitem=7\nIf Echo(item) Then\nMsgBox 1\nEnd If\nMsgBox item\nEnd Sub",
        &[
            ITEM_SEVEN,
            &[0x20, 0, 4, 2, 0x24, 0, 8, 2, 1, 0, 0x9c, 0],
            &[0xac, 0, 1, 0, 0x41, 0x40, 6, 2, 1, 0],
            &[0x6b, 0],
            SHOW_ITEM,
        ],
    );
    for (value, expected) in [(0, vec!["MsgBox(9)"]), (1, vec!["MsgBox(1)", "MsgBox(9)"])] {
        let echo = fixture(
            "Other",
            &format!(
                "Function Echo(ByRef item As Variant) As Long\nitem=9\nEcho={value}\nEnd Function"
            ),
            &[ITEM_NINE, &[0xac, 0, value, 0, 0x27, 0, 8, 2]],
        );
        assert_eq!(actions(vec![entry.clone(), echo]), expected);
    }
}

#[test]
fn branch_writeback_depends_on_the_actual_argument() {
    for (flag, expected) in [(0, "MsgBox(2)"), (1, "MsgBox(1)")] {
        let entry = fixture(
            "Caller",
            &format!("Sub Entry()\nitem=7\nChange item, {flag}\nMsgBox item\nEnd Sub"),
            &[
                ITEM_SEVEN,
                &[0x20, 0, 4, 2, 0xac, 0, flag, 0, 0x41, 0x40, 2, 2, 2, 0],
                SHOW_ITEM,
            ],
        );
        let change = fixture(
            "Other",
            "Sub Change(ByRef item As Variant, ByVal unknown As Long)\nIf unknown Then\nitem=1\nElse\nitem=2\nEnd If\nEnd Sub",
            &[
                &[0x20, 0, 12, 2, 0x9c, 0],
                &[0xac, 0, 1, 0, 0x27, 0, 4, 2],
                &[0x64, 0],
                &[0xac, 0, 2, 0, 0x27, 0, 4, 2],
                &[0x6b, 0],
            ],
        );
        assert_eq!(actions(vec![entry, change]), [expected]);
    }
}

#[test]
fn unknown_branch_joins_byref_values_before_the_next_read() {
    let entry = fixture(
        "Caller",
        "Sub Entry(ByVal unknown As Long)\nitem=7\nChange item, unknown\nMsgBox item\nEnd Sub",
        &[
            ITEM_SEVEN,
            &[0x20, 0, 4, 2, 0x20, 0, 12, 2, 0x41, 0x40, 2, 2, 2, 0],
            SHOW_ITEM,
        ],
    );
    for (right, expected) in [(1, "MsgBox(1)"), (2, "MsgBox(item)")] {
        let change = fixture(
            "Other",
            &format!(
                "Sub Change(ByRef item As Variant, ByVal unknown As Long)\nIf unknown Then\nitem=1\nElse\nitem={right}\nEnd If\nEnd Sub"
            ),
            &[
                &[0x20, 0, 12, 2, 0x9c, 0],
                &[0xac, 0, 1, 0, 0x27, 0, 4, 2],
                &[0x64, 0],
                &[0xac, 0, right, 0, 0x27, 0, 4, 2],
                &[0x6b, 0],
            ],
        );
        assert_eq!(actions(vec![entry.clone(), change]), [expected]);
    }
}

#[test]
fn selected_branch_locals_feed_subsequent_byval_calls() {
    let entry = fixture("Caller", "Sub Entry()\nVisit 7\nEnd Sub", &[VISIT_SEVEN]);
    let visit = fixture(
        "Worker",
        "Sub Visit(ByVal unknown As Variant)\nIf unknown Then\nitem=1\nElse\nitem=2\nEnd If\nChange item\nEnd Sub",
        &[
            &[0x20, 0, 12, 2, 0x9c, 0],
            &[0xac, 0, 1, 0, 0x27, 0, 4, 2],
            &[0x64, 0],
            &[0xac, 0, 2, 0, 0x27, 0, 4, 2],
            &[0x6b, 0],
            &[0x20, 0, 4, 2, 0x41, 0x40, 2, 2, 1, 0],
        ],
    );
    let change = fixture(
        "Other",
        "Sub Change(ByVal item As Variant)\nMsgBox item\nEnd Sub",
        &[SHOW_ITEM],
    );
    assert_eq!(actions(vec![entry, visit, change]), ["MsgBox(1)"]);
}

#[test]
fn sequential_calls_match_scalar_reference_semantics() {
    for by_ref in [false, true] {
        let mode = if by_ref { "ByRef" } else { "ByVal" };
        let echo = fixture(
            "Worker",
            &format!(
                "Function Echo({mode} item As Variant, ByVal unknown As Long) As Variant\nIf unknown Then\nEcho=item\nitem=4\nElse\nEcho=5\nitem=9\nEnd If\nEnd Function"
            ),
            &[
                &[0x20, 0, 12, 2, 0x9c, 0],
                &[0x20, 0, 4, 2, 0x27, 0, 8, 2],
                &[0xac, 0, 4, 0, 0x27, 0, 4, 2],
                &[0x64, 0],
                &[0xac, 0, 5, 0, 0x27, 0, 8, 2],
                ITEM_NINE,
                &[0x6b, 0],
            ],
        );
        for initial in [0, 3, 7] {
            for (first, second) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let mut line = Vec::new();
                for flag in [first, second] {
                    line.extend([0x20, 0, 4, 2, 0xac, 0, flag, 0, 0x24, 0, 8, 2, 2, 0]);
                }
                line.extend([0x20, 0, 4, 2, 0x41, 0x40, 6, 2, 3, 0]);
                let entry = fixture(
                    "Caller",
                    &format!(
                        "Sub Entry()\nitem={initial}\nMsgBox Echo(item,{first}), Echo(item,{second}), item\nEnd Sub"
                    ),
                    &[&[0xac, 0, initial, 0, 0x27, 0, 4, 2], &line],
                );
                let mut item = initial;
                let mut invoke = |flag| {
                    let (result, next) = if flag != 0 { (item, 4) } else { (5, 9) };
                    if by_ref {
                        item = next;
                    }
                    result
                };
                let a = invoke(first);
                let b = invoke(second);
                assert_eq!(
                    actions(vec![entry, echo.clone()]),
                    [format!("MsgBox({a}, {b}, {item})")],
                    "{mode}, initial={initial}, flags={first},{second}"
                );
            }
        }
    }
}
