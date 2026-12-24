//! Finds knots: groups of nodes in a graph that can all reach each other.

/// Tarjan's strongly connected components, without recursion. `edges` holds the
/// nodes each node leads to. Knots of one node are left out.
pub(super) fn find_knots(edges: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut search = KnotSearch {
        order: vec![None; edges.len()],
        lowest: vec![0; edges.len()],
        is_open: vec![false; edges.len()],
        open: Vec::new(),
        seen: 0,
    };
    let mut knots = Vec::new();
    for start in 0..edges.len() {
        if search.order[start].is_some() {
            continue;
        }
        search.enter(start);
        let mut path = vec![(start, edges[start].iter())];
        while let Some((node, targets)) = path.last_mut() {
            let node = *node;
            if let Some(&target) = targets.next() {
                match search.order[target] {
                    None => {
                        search.enter(target);
                        path.push((target, edges[target].iter()));
                    }
                    Some(order) if search.is_open[target] => search.lower(node, order),
                    Some(_) => {}
                }
                continue;
            }
            path.pop();
            if let Some((parent, _)) = path.last() {
                search.lower(*parent, search.lowest[node]);
            }
            knots.extend(search.leave(node));
        }
    }
    knots
}

struct KnotSearch {
    /// When each node was first seen.
    order: Vec<Option<usize>>,
    /// The earliest open node each node can reach.
    lowest: Vec<usize>,
    is_open: Vec<bool>,
    /// Nodes seen but not yet in a finished knot.
    open: Vec<usize>,
    seen: usize,
}

impl KnotSearch {
    fn enter(&mut self, node: usize) {
        self.order[node] = Some(self.seen);
        self.lowest[node] = self.seen;
        self.seen += 1;
        self.open.push(node);
        self.is_open[node] = true;
    }

    fn lower(&mut self, node: usize, order: usize) {
        self.lowest[node] = self.lowest[node].min(order);
    }

    /// Returns the knot that starts at `node`, if there is one.
    fn leave(&mut self, node: usize) -> Option<Vec<usize>> {
        if self.order[node] != Some(self.lowest[node]) {
            return None;
        }
        let start = self.open.iter().rposition(|n| *n == node)?;
        let mut knot = self.open.split_off(start);
        for member in &knot {
            self.is_open[*member] = false;
        }
        knot.sort_unstable();
        (knot.len() > 1).then_some(knot)
    }
}
