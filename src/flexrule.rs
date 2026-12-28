//! Crowbar++ Common.GetFlexRule: convert flex rule VM ops into a QC
//! expression string (ops 1-8, 13-21), including the approximation
//! warning for DMX-only ops.

use crate::mdl::{FlexController, FlexRule};

#[derive(Clone)]
struct E {
    expr: String,
    prec: i32,
}

fn round6(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

fn fmt_flex(v: f64) -> String {
    // Math.Round(v, 6).ToString("0.######")
    let r = round6(v);
    if r == 0.0 {
        "0".to_string()
    } else {
        format!("{}", r)
    }
}

fn paren(e: &E, min_prec: i32) -> String {
    if e.prec >= min_prec {
        e.expr.clone()
    } else {
        format!("({})", e.expr)
    }
}

fn to_integer(s: &str) -> Option<i64> {
    s.trim()
        .parse::<i64>()
        .ok()
        .or_else(|| s.trim().parse::<f64>().ok().map(|v| v as i64))
}

fn norm_range(c: &FlexController) -> String {
    let min = fmt_flex(c.min as f64);
    let max = fmt_flex(c.max as f64);
    format!(
        "(min(max(({} - {}) / ({} - {}), 0), 1))",
        c.name, min, max, min
    )
}

/// Common.GetFlexRule. `flex_descs` are the flex description names.
pub fn get_flex_rule(
    flex_descs: &[String],
    flex_controllers: &[FlexController],
    flex_rule: &FlexRule,
) -> String {
    let target = flex_descs
        .get(flex_rule.flex_index as usize)
        .cloned()
        .unwrap_or_default();
    let mut text = format!("\t%{} = ", target);
    if flex_rule.ops.is_empty() {
        return text;
    }
    let mut stack: Vec<E> = Vec::new();
    let mut approximation = false;
    let mut error = false;
    for op in &flex_rule.ops {
        match op.op {
            1 => stack.push(E {
                expr: fmt_flex(op.value as f64),
                prec: 10,
            }),
            2 => {
                let Some(c) = flex_controllers.get(op.index as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                stack.push(E {
                    expr: c.name.clone(),
                    prec: 10,
                });
            }
            3 => {
                let Some(d) = flex_descs.get(op.index as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                stack.push(E {
                    expr: format!("%{}", d),
                    prec: 10,
                });
            }
            4 => {
                let Some(r) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(l) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                stack.push(E {
                    expr: format!("{} + {}", l.expr, r.expr),
                    prec: 1,
                });
            }
            5 => {
                if stack.len() >= 2 {
                    let r = stack.pop().unwrap();
                    let l = stack.pop().unwrap();
                    stack.push(E {
                        expr: format!("{} - {}", l.expr, r.expr),
                        prec: 1,
                    });
                } else {
                    let Some(a) = stack.pop() else {
                        return "// [Empty flex rule found and ignored.]".to_string();
                    };
                    stack.push(E {
                        expr: format!("-({})", a.expr),
                        prec: 10,
                    });
                }
            }
            6 | 7 => {
                let Some(r) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(l) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let sym = if op.op == 6 { "*" } else { "/" };
                stack.push(E {
                    expr: format!("{} {} {}", paren(&l, 2), sym, paren(&r, 2)),
                    prec: 2,
                });
            }
            8 => {
                let Some(a) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                stack.push(E {
                    expr: format!("-({})", a.expr),
                    prec: 10,
                });
            }
            9..=12 => {}
            13 => {
                let Some(r) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(l) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                stack.push(E {
                    expr: format!("max({}, {})", paren(&l, 5), paren(&r, 5)),
                    prec: 5,
                });
            }
            14 => {
                let Some(r) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(l) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                stack.push(E {
                    expr: format!("min({}, {})", paren(&l, 5), paren(&r, 5)),
                    prec: 5,
                });
            }
            15 => {
                let Some(c) = flex_controllers.get(op.index as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                stack.push(E {
                    expr: format!(
                        "(1 - (min(max({} + 1, 0), 1)))",
                        c.name
                    ),
                    prec: 5,
                });
                approximation = true;
            }
            16 => {
                let Some(c) = flex_controllers.get(op.index as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                stack.push(E {
                    expr: format!("(min(max({}, 0), 1))", c.name),
                    prec: 5,
                });
                approximation = true;
            }
            17 => {
                let Some(ctrl) = flex_controllers.get(op.index as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(e15) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(idx) = to_integer(&e15.expr) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(other) = flex_controllers.get(idx as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let the_name = other.name.clone();
                let Some(e16) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(e17) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(e18) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(e19) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let text4 = format!(
                    "min(1, (-min(0, ({} - {}))))",
                    e19.expr, the_name
                );
                let text5 = format!(
                    "min(1, (-min(0, ({} - {}))))",
                    the_name, e18.expr
                );
                let text6 = format!(
                    "min(max(({} - {}) / ({} - {}), 0), 1)",
                    the_name, e19.expr, e18.expr, e19.expr
                );
                let text7 = format!(
                    "-(min(1, (-min(0, ({} - {})))) - 1)",
                    the_name, e18.expr
                );
                let text8 = format!(
                    "-(min(1, (-min(0, ({} - {})))) - 1)",
                    e17.expr, the_name
                );
                let text9 = format!(
                    "min(1, (-min(0, ({} - {}))))",
                    e17.expr, the_name
                );
                let text10 = format!(
                    "min(1, (-min(0, ({} - {}))))",
                    the_name, e16.expr
                );
                let text11 = format!(
                    "(1 - (min(max(({} - {}) / ({} - {}), 0), 1)))",
                    the_name, e17.expr, e16.expr, e17.expr
                );
                let blended = format!(
                    "(({} * {}) * {}) + ({} * {}) + (({} * {}) * {})",
                    text4, text5, text6, text7, text8, text9, text10, text11
                );
                stack.push(E {
                    expr: format!("(({}) * ({}))", blended, ctrl.name),
                    prec: 5,
                });
                approximation = true;
            }
            18 => {
                let idx = op.index;
                let Some(first) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let mut text12 = first.expr;
                for _ in 2..=idx {
                    let Some(next) = stack.pop() else {
                        return "// [Empty flex rule found and ignored.]".to_string();
                    };
                    text12 = format!("{} * {}", text12, next.expr);
                }
                stack.push(E {
                    expr: format!("({})", text12),
                    prec: 5,
                });
                approximation = true;
            }
            19 => {
                let idx = op.index;
                let Some(first) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let mut text13 = first.expr;
                for _ in 2..=idx {
                    let Some(next) = stack.pop() else {
                        return "// [Empty flex rule found and ignored.]".to_string();
                    };
                    text13 = format!("{} * {}", text13, next.expr);
                }
                let Some(base) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let all = format!("({} * (1 - {}))", base.expr, text13);
                stack.push(E {
                    expr: format!("({})", all),
                    prec: 5,
                });
                approximation = true;
            }
            20 => {
                let Some(ctrl2) = flex_controllers.get(op.index as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let text16 = norm_range(ctrl2);
                let Some(e22) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(idx3) = to_integer(&e22.expr) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(ctrl3) = flex_controllers.get(idx3 as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let text19 = norm_range(ctrl3);
                let Some(_e23) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(e24) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(idx4) = to_integer(&e24.expr) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(ctrl4) = flex_controllers.get(idx4 as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let text22 = format!(
                    "(-1 + 2 * {})",
                    norm_range(ctrl4)
                );
                let expr = format!(
                    "(min(1, (1 - {})) * (1 - {}) * {})",
                    text22, text16, text19
                );
                stack.push(E { expr, prec: 5 });
                approximation = true;
            }
            21 => {
                let Some(ctrl5) = flex_controllers.get(op.index as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let text25 = norm_range(ctrl5);
                let Some(e25) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(idx6) = to_integer(&e25.expr) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(ctrl6) = flex_controllers.get(idx6 as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let text28 = norm_range(ctrl6);
                let Some(_e26) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(e27) = stack.pop() else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(idx7) = to_integer(&e27.expr) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let Some(ctrl7) = flex_controllers.get(idx7 as usize) else {
                    return "// [Empty flex rule found and ignored.]".to_string();
                };
                let text31 = format!(
                    "(-1 + 2 * {})",
                    norm_range(ctrl7)
                );
                let expr = format!(
                    "(min(1, (1 + {})) * {} * {})",
                    text31, text25, text28
                );
                stack.push(E { expr, prec: 5 });
                approximation = true;
            }
            _ => {
                stack.clear();
                error = true;
                break;
            }
        }
    }
    if stack.is_empty() {
        return "// [Empty flex rule found and ignored.]".to_string();
    }
    if approximation {
        text.push_str(&stack.last().unwrap().expr);
        text.push_str(
            " // WARNING: Expression is an approximation of what can only be done via DMX file.",
        );
        text
    } else if stack.len() == 1 {
        text.push_str(&stack[0].expr);
        text
    } else {
        let _ = error;
        format!(
            "// {}{} // ERROR: Unknown flex operation.",
            text,
            stack.last().unwrap().expr
        )
    }
}
