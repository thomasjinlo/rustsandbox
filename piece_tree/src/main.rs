struct Node {
    c: char,
    p: Option<usize>,
    l: Option<usize>,
    r: Option<usize>,
}

struct Tree {
    root: Option<usize>,
    nodes: Vec<Node>,
    count: usize,
}

impl Tree {
    fn insert(&mut self, c: char) -> usize {
        self.nodes[self.count] = Node {
            c,
            p: None,
            l: None,
            r: None,
        };
        self.count += 1;
        self.count
    }

    //    p (x's parent)  p
    //    |               |
    //    x               y
    //   / \             /
    //  a   y   =>      x
    //  \  /          / \
    //   b           a   b
    fn left_rotate(&mut self, x: usize) {
        // set y
        let Some(y) = self.nodes[x].r else { return };

        // set b under x
        let b = self.nodes[y].l;
        self.nodes[x].r = b;
        if let Some(b) = b {
            self.nodes[b].p = Some(x);
        }

        // set y's parent to x's parent
        let p = self.nodes[x].p;
        self.nodes[y].p = p;

        // set x under y
        self.nodes[y].l = Some(x);
        self.nodes[x].p = Some(y);

        match p {
            None => self.root = Some(y),
            Some(p) if self.nodes[p].l == Some(x) => self.nodes[p].l = Some(y),
            Some(p) => self.nodes[p].r = Some(y),
        }
    }


    //       p (y's parent)    p
    //       |                 |
    //       y                 x
    //      /      =>         / \
    //     x                 a   y
    //   / \                 \  /
    //  a   b                 b
    fn right_rotation(&mut self, y: usize) {
        // set x
        let Some(x) = self.nodes[y].l else { return };

        // set b under y
        let b = self.nodes[x].r;
        self.nodes[y].l = b;
        if let Some(b) = b {
            self.nodes[b].p = Some(y);
        }

        // set x's parent to y's parent
        let p = self.nodes[y].p;
        self.nodes[x].p = p;

        // set y under x
        self.nodes[x].r = Some(y);
        self.nodes[y].p = Some(x);

        match p {
            None => self.root = Some(x),
            Some(p) if self.nodes[p].l == Some(y) => self.nodes[p].l = Some(x),
            Some(p) => self.nodes[p].r = Some(x),
        }
    }
}

fn main() {
    let mut t = Tree {
        root: None,
        nodes: Vec::with_capacity(1024),
        count: 0,
    };

    // manually build out the tree
    //
    //         a
    //     b        c
    //  d     e  f     g
    let a_idx = t.insert('a');
    let b_idx = t.insert('b');
    let c_idx = t.insert('c');
    let d_idx = t.insert('d');
    let e_idx = t.insert('e');
    let f_idx = t.insert('f');
    let g_idx = t.insert('g');

    let a = &mut t.nodes[a_idx];
    a.l = Some(b_idx);
    a.r = Some(c_idx);

    let b = &mut t.nodes[b_idx];
    b.p = Some(a_idx);
    b.p = Some(a_idx);
    b.l = Some(d_idx);
    b.r = Some(e_idx);

    let c = &mut t.nodes[c_idx];
    c.p = Some(a_idx);
    c.p = Some(a_idx);

    let d = &mut t.nodes[d_idx];
    d.p = Some(b_idx);
    let e = &mut t.nodes[e_idx];
    e.p = Some(b_idx);

    let f = &mut t.nodes[f_idx];
    f.p = Some(c_idx);
    let g = &mut t.nodes[g_idx];
    g.p = Some(c_idx);
}
