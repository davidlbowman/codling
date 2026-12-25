use std::rc::Rc;

pub type Formula = Rc<dyn Fn(&Sheet) -> Result<f64, Box<str>>>; //~

pub enum Cell {
    Empty,
    Number(f64),
    Formula(Formula),
}

pub struct Sheet {
    cells: Vec<Cell>,
}

#[derive(Debug)]
pub enum CellError {
    OutOfSheet(usize),
    Formula(Box<str>),
}

impl Sheet {
    pub fn new(cells: Vec<Cell>) -> Self {
        Self { cells }
    }

    pub fn value(&self, index: usize) -> Result<f64, CellError> {
        match self.cells.get(index) {
            None => Err(CellError::OutOfSheet(index)),
            Some(Cell::Empty) => Ok(0.0),
            Some(Cell::Number(number)) => Ok(*number),
            Some(Cell::Formula(formula)) => formula(self).map_err(CellError::Formula),
        }
    }
}

pub fn ratio(top: usize, bottom: usize) -> Formula {
    Rc::new(move |sheet| {
        let get = |index| sheet.value(index).map_err(|e| format!("{e:?}").into_boxed_str()); //?
        let bottom = get(bottom)?;
        if bottom == 0.0 { Err("division by zero".into()) } else { Ok(get(top)? / bottom) } //?
    })
}
