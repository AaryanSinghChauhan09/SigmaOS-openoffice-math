use sigmaos_openoffice_math::MathFormula;
use std::collections::BTreeMap;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("usage: sigmaos-openoffice-math '<expr>' [var=value ...]");
        println!("  e.g. 'x*y + x^2' x=4 y=2");
        return;
    }
    let mut vars = BTreeMap::new();
    for a in &args[2..] {
        if let Some((k, v)) = a.split_once('=') {
            if let Ok(n) = v.parse() {
                vars.insert(k.to_string(), n);
            }
        }
    }
    match MathFormula::parse(&args[1]) {
        Ok(f) => match f.eval(&vars) {
            Ok(v) => println!("{} = {}", args[1], v),
            Err(e) => eprintln!("eval error: {e}"),
        },
        Err(e) => eprintln!("parse error: {e}"),
    }
}
