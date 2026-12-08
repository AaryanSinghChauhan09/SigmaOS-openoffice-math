//! SigmaOS-openoffice-math — math formula parser and evaluator.
//!
//! Recursive-descent parser for arithmetic expressions
//! supporting add/sub/mul/div/power, parentheses, unary minus,
//! numbers, and named variables. Produces a MathNode AST;
//! the evaluator resolves variables from a scope map.
//! Inspired by LibreOffice Math and standard expression grammars.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum MathNode {
    Number(f64),
    Symbol(String),
    Add(Box<MathNode>, Box<MathNode>),
    Sub(Box<MathNode>, Box<MathNode>),
    Mul(Box<MathNode>, Box<MathNode>),
    Div(Box<MathNode>, Box<MathNode>),
    Neg(Box<MathNode>),
    Fraction(Box<MathNode>, Box<MathNode>),
    Exponent(Box<MathNode>, Box<MathNode>),
}

pub struct MathFormula {
    pub root: MathNode,
}

impl MathFormula {
    pub fn fraction(num: MathNode, den: MathNode) -> Self {
        Self {
            root: MathNode::Fraction(Box::new(num), Box::new(den)),
        }
    }

    /// Parse an expression string.
    pub fn parse(input: &str) -> Result<Self, String> {
        let mut p = Parser {
            chars: input.chars().collect(),
            pos: 0,
        };
        let root = p.expr()?;
        p.skip_ws();
        if p.pos != p.chars.len() {
            return Err(format!("unexpected '{}' at pos {}", p.chars[p.pos], p.pos));
        }
        Ok(Self { root })
    }

    /// Evaluate with a variable scope.
    pub fn eval(&self, vars: &BTreeMap<String, f64>) -> Result<f64, String> {
        eval_node(&self.root, vars)
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }
    fn skip_ws(&mut self) {
        while self.peek().is_some_and(|c| c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn eat(&mut self, c: char) -> bool {
        self.skip_ws();
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expr(&mut self) -> Result<MathNode, String> {
        let mut lhs = self.term()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('+') => {
                    self.bump();
                    lhs = MathNode::Add(Box::new(lhs), Box::new(self.term()?));
                }
                Some('-') => {
                    self.bump();
                    lhs = MathNode::Sub(Box::new(lhs), Box::new(self.term()?));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn term(&mut self) -> Result<MathNode, String> {
        let mut lhs = self.factor()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('*') => {
                    self.bump();
                    lhs = MathNode::Mul(Box::new(lhs), Box::new(self.factor()?));
                }
                Some('/') => {
                    self.bump();
                    lhs = MathNode::Div(Box::new(lhs), Box::new(self.factor()?));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn factor(&mut self) -> Result<MathNode, String> {
        let base = self.unary()?;
        self.skip_ws();
        if self.eat('^') {
            let exp = self.factor()?; // right-assoc
            return Ok(MathNode::Exponent(Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn unary(&mut self) -> Result<MathNode, String> {
        self.skip_ws();
        if self.eat('-') {
            return Ok(MathNode::Neg(Box::new(self.unary()?)));
        }
        if self.eat('+') {
            return self.unary();
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<MathNode, String> {
        self.skip_ws();
        match self.peek() {
            Some('(') => {
                self.bump();
                let e = self.expr()?;
                if !self.eat(')') {
                    return Err("missing ')'".into());
                }
                Ok(e)
            }
            Some(c) if c.is_ascii_digit() || c == '.' => self.number(),
            Some(c) if c.is_alphabetic() || c == '_' => self.symbol(),
            Some(c) => Err(format!("unexpected '{}'", c)),
            None => Err("unexpected end of input".into()),
        }
    }

    fn number(&mut self) -> Result<MathNode, String> {
        let s = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
            self.pos += 1;
        }
        let text: String = self.chars[s..self.pos].iter().collect();
        text.parse::<f64>()
            .map(MathNode::Number)
            .map_err(|_| format!("bad number '{text}'"))
    }

    fn symbol(&mut self) -> Result<MathNode, String> {
        let s = self.pos;
        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            self.pos += 1;
        }
        let name: String = self.chars[s..self.pos].iter().collect();
        Ok(MathNode::Symbol(name))
    }
}

fn eval_node(n: &MathNode, vars: &BTreeMap<String, f64>) -> Result<f64, String> {
    match n {
        MathNode::Number(v) => Ok(*v),
        MathNode::Symbol(name) => {
            if name == "pi" {
                return Ok(std::f64::consts::PI);
            }
            if name == "e" {
                return Ok(std::f64::consts::E);
            }
            vars.get(name)
                .copied()
                .ok_or_else(|| format!("undefined variable '{name}'"))
        }
        MathNode::Add(a, b) => Ok(eval_node(a, vars)? + eval_node(b, vars)?),
        MathNode::Sub(a, b) => Ok(eval_node(a, vars)? - eval_node(b, vars)?),
        MathNode::Mul(a, b) => Ok(eval_node(a, vars)? * eval_node(b, vars)?),
        MathNode::Div(a, b) => {
            let d = eval_node(b, vars)?;
            if d == 0.0 {
                Err("division by zero".into())
            } else {
                Ok(eval_node(a, vars)? / d)
            }
        }
        MathNode::Neg(a) => Ok(-eval_node(a, vars)?),
        MathNode::Fraction(a, b) => {
            let d = eval_node(b, vars)?;
            if d == 0.0 {
                Err("division by zero".into())
            } else {
                Ok(eval_node(a, vars)? / d)
            }
        }
        MathNode::Exponent(a, b) => Ok(eval_node(a, vars)?.powf(eval_node(b, vars)?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(s: &str) -> f64 {
        MathFormula::parse(s)
            .unwrap()
            .eval(&BTreeMap::new())
            .unwrap()
    }

    #[test]
    fn arithmetic() {
        assert!((ev("1+2*3") - 7.0).abs() < 1e-9);
        assert!((ev("(1+2)*3") - 9.0).abs() < 1e-9);
        assert!((ev("10/4") - 2.5).abs() < 1e-9);
        assert!((ev("2^3^2") - 512.0).abs() < 1e-9); // right assoc
        assert!((ev("-5+3") - -2.0).abs() < 1e-9);
        assert!((ev("pi") - std::f64::consts::PI).abs() < 1e-9);
    }

    #[test]
    fn variables() {
        let mut v = BTreeMap::new();
        v.insert("x".to_string(), 4.0);
        v.insert("y".to_string(), 2.0);
        let f = MathFormula::parse("x*y + x^2").unwrap();
        assert!((f.eval(&v).unwrap() - 24.0).abs() < 1e-9);
    }

    #[test]
    fn errors() {
        assert!(MathFormula::parse("1+").is_err());
        assert!(MathFormula::parse("(1+2").is_err());
        assert!(MathFormula::parse("1 2").is_err());
        let f = MathFormula::parse("1/0").unwrap();
        assert!(f.eval(&BTreeMap::new()).is_err());
    }

    #[test]
    fn fraction_ctor() {
        let f = MathFormula::fraction(MathNode::Number(1.0), MathNode::Symbol("x".into()));
        let mut v = BTreeMap::new();
        v.insert("x".into(), 4.0);
        assert!((f.eval(&v).unwrap() - 0.25).abs() < 1e-9);
    }
}
