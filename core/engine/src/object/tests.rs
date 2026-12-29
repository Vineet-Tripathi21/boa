use crate::{JsNativeErrorKind, TestAction, error::RuntimeLimitError, run_test_actions};
use boa_macros::js_str;
use indoc::indoc;

#[test]
fn ordinary_has_instance_nonobject_prototype() {
    run_test_actions([TestAction::assert_native_error(
        indoc! {r#"
            function C() {}
            C.prototype = 1
            String instanceof C
        "#},
        JsNativeErrorKind::Type,
        "function has non-object prototype in instanceof check",
    )]);
}

#[test]
fn object_properties_return_order() {
    run_test_actions([
        TestAction::run_harness(),
        TestAction::run(indoc! {r#"
                var o = {
                    p1: 'v1',
                    p2: 'v2',
                    p3: 'v3',
                };
                o.p4 = 'v4';
                o[2] = 'iv2';
                o[0] = 'iv0';
                o[1] = 'iv1';
                delete o.p1;
                delete o.p3;
                o.p1 = 'v1';
            "#}),
        TestAction::assert(r#"arrayEquals(Object.keys(o), [ "0", "1", "2", "p2", "p4", "p1" ])"#),
        TestAction::assert(
            r#"arrayEquals(Object.values(o), [ "iv0", "iv1", "iv2", "v2", "v4", "v1" ])"#,
        ),
    ]);
}

#[test]
fn ordinary_to_primitive_can_be_reentrant() {
    run_test_actions([
        TestAction::assert_eq(
            indoc! {r#"
                let calls = 0;
                const o = {
                    toString() {
                        return ++calls === 1 ? "outer(" + String(o) + ")" : "inner";
                    },
                };
                String(o)
            "#},
            js_str!("outer(inner)"),
        ),
        TestAction::assert_eq(
            indoc! {r#"
                let depth = 0;
                const n = { valueOf() { return ++depth === 1 ? +n + 1 : 41; } };
                +n
            "#},
            42,
        ),
        TestAction::assert_eq("calls + depth", 4),
    ]);
}

#[test]
fn ordinary_to_primitive_infinite_recursion() {
    run_test_actions([TestAction::assert_runtime_limit_error(
        "const o = { toString() { return String(o); } }; String(o)",
        RuntimeLimitError::Recursion,
    )]);
}
