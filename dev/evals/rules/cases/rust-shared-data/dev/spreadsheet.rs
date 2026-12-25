use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub struct Cell {
    pub text: String,
}

pub fn share_all(cells: Vec<Cell>) -> impl Fn(usize) -> String {
    let cells = Rc::new(RefCell::new(Rc::new(RefCell::new(cells)))); //~
    move |index| cells.borrow().borrow()[index].text.clone()
}

pub fn share_once(cells: Vec<Cell>) -> impl Fn(usize) -> String {
    let cells = Rc::new(RefCell::new(cells));
    move |index| cells.borrow()[index].text.clone()
}

pub fn twice(title: &str) -> usize {
    let title = Arc::new(Arc::<str>::from(title)); //~
    title.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads() {
        let names: Arc<Vec<&str>> = Arc::new(vec!["a"]);
        let read = share_once(vec![Cell { text: names[0].to_owned() }]);
        assert_eq!(read(0), "a");
    }
}
