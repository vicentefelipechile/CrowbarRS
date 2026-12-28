use crowbar_rs::flexrule::get_flex_rule;
use crowbar_rs::mdl::{FlexController, FlexOp, FlexRule};

fn ctrl(name: &str, min: f32, max: f32) -> FlexController {
    FlexController {
        type_name: "flex".to_string(),
        name: name.to_string(),
        min,
        max,
    }
}

fn op(op: i32, index: i32, value: f32) -> FlexOp {
    FlexOp { op, index, value }
}

fn descs() -> Vec<String> {
    vec!["alpha".to_string(), "beta".to_string()]
}

fn ctrls() -> Vec<FlexController> {
    vec![
        ctrl("fx_a", 0.0, 1.0),
        ctrl("fx_b", -1.0, 2.0),
        ctrl("fx_c", 0.0, 4.0),
    ]
}

#[test]
fn flex_rule_basic_operations() {
    let d = descs();
    let c = ctrls();
    assert_eq!(
        get_flex_rule(
            &d,
            &c,
            &FlexRule {
                flex_index: 0,
                ops: vec![]
            }
        ),
        "\t%alpha = "
    );
    // %alpha = fx_a + fx_b * fx_c
    let rule = FlexRule {
        flex_index: 0,
        ops: vec![
            op(2, 0, 0.0),
            op(2, 1, 0.0),
            op(2, 2, 0.0),
            op(6, 0, 0.0),
            op(4, 0, 0.0),
        ],
    };
    assert_eq!(get_flex_rule(&d, &c, &rule), "\t%alpha = fx_a + fx_b * fx_c");
    // Parenthesized (fx_a + fx_b) * fx_c
    let rule = FlexRule {
        flex_index: 0,
        ops: vec![
            op(2, 0, 0.0),
            op(2, 1, 0.0),
            op(4, 0, 0.0),
            op(2, 2, 0.0),
            op(6, 0, 0.0),
        ],
    };
    assert_eq!(
        get_flex_rule(&d, &c, &rule),
        "\t%alpha = (fx_a + fx_b) * fx_c"
    );
    // Constant, flex desc, subtraction, unary minus, division, max/min.
    let rule = FlexRule {
        flex_index: 1,
        ops: vec![
            op(1, 0, 1.5),
            op(3, 0, 0.0),
            op(7, 0, 0.0),
            op(8, 0, 0.0),
            op(2, 0, 0.0),
            op(13, 0, 0.0),
            op(2, 1, 0.0),
            op(14, 0, 0.0),
        ],
    };
    assert_eq!(
        get_flex_rule(&d, &c, &rule),
        "\t%beta = min(max(-(1.5 / %alpha), fx_a), fx_b)"
    );
}

#[test]
fn flex_rule_approximation_and_unknown_ops() {
    let d = descs();
    let c = ctrls();
    // op 15 (invert) carries the DMX approximation warning.
    let rule = FlexRule {
        flex_index: 0,
        ops: vec![op(15, 0, 0.0)],
    };
    let out = get_flex_rule(&d, &c, &rule);
    assert_eq!(
        out,
        "\t%alpha = (1 - (min(max(fx_a + 1, 0), 1))) // WARNING: Expression is an approximation of what can only be done via DMX file."
    );
    // op 16 (clamp) warning too.
    let rule = FlexRule {
        flex_index: 0,
        ops: vec![op(16, 1, 0.0)],
    };
    assert!(get_flex_rule(&d, &c, &rule).ends_with("DMX file."));
    // op 18 (product of N) -> warning.
    let rule = FlexRule {
        flex_index: 0,
        ops: vec![op(2, 0, 0.0), op(2, 1, 0.0), op(18, 2, 0.0)],
    };
    assert_eq!(
        get_flex_rule(&d, &c, &rule),
        "\t%alpha = (fx_b * fx_a) // WARNING: Expression is an approximation of what can only be done via DMX file."
    );
    // Unknown op with empty stack -> ignored comment.
    let rule = FlexRule {
        flex_index: 0,
        ops: vec![op(99, 0, 0.0)],
    };
    assert_eq!(
        get_flex_rule(&d, &c, &rule),
        "// [Empty flex rule found and ignored.]"
    );
    // Ops 20/21 use numeric controller indices pushed as constants.
    let rule = FlexRule {
        flex_index: 0,
        ops: vec![
            op(1, 0, 2.0),
            op(1, 0, 1.0),
            op(1, 0, 0.0),
            op(20, 2, 0.0),
        ],
    };
    let out = get_flex_rule(&d, &c, &rule);
    assert!(
        out.contains("min(1, (1 - (-1 + 2 * (min(max((fx_c - 0)"),
        "{}",
        out
    );
    assert!(out.ends_with("DMX file."));
    let rule = FlexRule {
        flex_index: 0,
        ops: vec![
            op(1, 0, 2.0),
            op(1, 0, 1.0),
            op(1, 0, 0.0),
            op(21, 2, 0.0),
        ],
    };
    let out = get_flex_rule(&d, &c, &rule);
    assert!(
        out.contains("min(1, (1 + (-1 + 2 * (min(max((fx_c - 0)"),
        "{}",
        out
    );
    assert!(out.ends_with("DMX file."));
}
