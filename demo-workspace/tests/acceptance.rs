use agent_demo::add;
#[test]
fn adds_integers() { assert_eq!(add(2, 3), 5); assert_eq!(add(-2, 3), 1); }
