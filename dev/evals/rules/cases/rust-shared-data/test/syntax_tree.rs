use std::fmt::Debug;
use std::rc::{Rc, Weak};

pub trait Pointer<T: ?Sized> {}

impl<T: ?Sized> Pointer<T> for Rc<T> {}

#[derive(Clone, Debug)]
pub enum Expression {
    Name(Rc<String>), //~
    Number(f64),
    Call { function: Rc<Expression>, arguments: Rc<[Expression]> },
    Block(Rc<Vec<Expression>>), //~
}

pub struct Scope {
    outer: Weak<Scope>,
    names: Rc<Vec<Rc<str>>>, //~
}

impl Scope {
    pub fn has(&self, name: &str) -> bool {
        self.names.iter().any(|known| &**known == name)
            || self.outer.upgrade().is_some_and(|outer| outer.has(name))
    }
}

pub fn size(expression: &Expression) -> usize {
    match expression {
        Expression::Name(_) | Expression::Number(_) => 1,
        Expression::Call { function, arguments } => {
            size(function) + arguments.iter().map(size).sum::<usize>()
        }
        Expression::Block(parts) => parts.iter().map(size).sum(),
    }
}

pub fn block<P>(parts: P) -> Expression
where
    P: IntoIterator<Item = Expression> + Debug,
{
    Expression::Block(parts.into_iter().collect::<Vec<_>>().into()) //?
}
