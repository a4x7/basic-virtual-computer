use comp::*;

fn main() {
    let mut comp = Comp::new(128);
    comp.code = vec![
        ("mov", vec![Argument::Indirect(&Argument::Immediate(127)), Argument::Immediate(100)]),
        ("inc", vec![Argument::Reg(&Register::Ac)]),
        ("cmp", vec![Argument::Reg(&Register::Ac), Argument::Immediate(10000000)]),
        ("jne", vec![Argument::Immediate(0)]),
    ];
    comp.run();
    println!("{}", comp);
}
