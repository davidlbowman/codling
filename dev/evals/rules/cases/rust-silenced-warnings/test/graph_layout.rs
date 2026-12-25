#[derive(Clone, Copy, Debug, Default)]
pub struct Node {
    pub x: f32,
    pub y: f32,
}

pub struct Layout {
    nodes: Vec<Node>,
    edges: Vec<(usize, usize)>,
}

#[allow(clippy::all)] #[inline] //~
fn distance(a: Node, b: Node) -> f32 {
    return ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
}

impl Layout {
    pub fn new(nodes: Vec<Node>, edges: Vec<(usize, usize)>) -> Self {
        Self { nodes, edges }
    }

    pub fn relax(&mut self) {
        #[expect(clippy::needless_range_loop)]
        for i in 0..self.edges.len() {
            let (from, to) = self.edges[i];
            let pull = (distance(self.nodes[from], self.nodes[to]) - 1.0) * 0.1;
            self.nodes[from].x += pull;
            self.nodes[to].x -= pull;
        }
    }

    pub fn length(&self) -> f32 {
        let total = |sum, &(a, b): &(usize, usize)| {
            #[allow(unused_parens)] //~
            let step = (distance(self.nodes[a], self.nodes[b]));
            sum + step
        };
        self.edges.iter().fold(0.0, total)
    }
}
