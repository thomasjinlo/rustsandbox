use std::collections::VecDeque;

#[derive(PartialEq)]
enum Color {
    Red,
    Black,
}

struct Node {
    c: Color,
    k: u32,
    p: Option<usize>,
    l: Option<usize>,
    r: Option<usize>,
}

struct RedBlackTree {
    root: Option<usize>,
    nodes: Vec<Node>,
    free: Vec<usize>,
}

impl RedBlackTree {
    fn insert(&mut self, k: u32) -> usize {
        let node = Node {
            c: Color::Red,
            k,
            p: None,
            l: None,
            r: None,
        };
        match self.free.pop() {
            Some(i) => {
                self.nodes[i] = node;
                i
            }
            None => {
                self.nodes.push(node);
                self.nodes.len() - 1
            }
        }
    }

    //        LEFT ROTATION on x
    //
    //       p                 p
    //       |                 |
    //       y                 x
    //      /       <==       / \
    //     x                 a   y
    //    / \                   /
    //   a   b                 b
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

    //       RIGHT ROTATION on y
    //
    //       p                 p
    //       |                 |
    //       y                 x
    //      /       ==>       / \
    //     x                 a   y
    //    / \                   /
    //   a   b                 b
    fn right_rotate(&mut self, y: usize) {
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

    fn rb_insert(&mut self, k: u32) {
        let z = self.insert(k);
        let mut parent = None;
        let mut current = self.root;

        // find z's parent
        while let Some(x) = current {
            parent = Some(x);
            current = match self.nodes[z].k < self.nodes[x].k {
                true => self.nodes[x].l,
                false => self.nodes[x].r,
            };
        }

        // set z's parent
        self.nodes[z].p = parent;
        match parent {
            None => self.root = Some(z),
            Some(p) if self.nodes[z].k < self.nodes[p].k => self.nodes[p].l = Some(z),
            Some(p) => self.nodes[p].r = Some(z),
        }

        self.rb_insert_fixup(z);
    }

    // p = parent
    // g = grandparent
    // u = uncle
    fn rb_insert_fixup(&mut self, mut z: usize) {
        while let Some(p) = self.nodes[z].p {
            if self.nodes[p].c != Color::Red {
                break;
            }
            let g = self.nodes[p].p.unwrap();

            if self.nodes[g].l == Some(p) {
                let u = self.nodes[g].r;

                // Case 1: red uncle. Recolor and move up.
                if let Some(u) = u.filter(|&u| self.nodes[u].c == Color::Red) {
                    self.nodes[p].c = Color::Black;
                    self.nodes[u].c = Color::Black;
                    self.nodes[g].c = Color::Red;
                    z = g;
                    continue;
                }

                // Case 2: z is an inner child with zig-zag pattern
                // left rotate to get into case 3 shape
                //       g                g
                //      /                /
                //     p (red)   =>     z (red)
                //      \              /
                //       z (red)      p (red)
                if Some(z) == self.nodes[p].r {
                    self.left_rotate(p);
                    z = p;
                    continue;
                }

                // Case 3: z and p swapped. right rotate + recolor to finalize balance
                //         g (black)        p (black)
                //        /               /  \
                //       p (red)  =>     /    \
                //      /               /      \
                //     z (red)        z (red)   g (red)
                self.nodes[p].c = Color::Black;
                self.nodes[g].c = Color::Red;
                self.right_rotate(g);
            } else {
                let u = self.nodes[g].l;

                // Case 1: red uncle. Recolor and move up.
                if let Some(u) = u.filter(|&u| self.nodes[u].c == Color::Red) {
                    self.nodes[p].c = Color::Black;
                    self.nodes[u].c = Color::Black;
                    self.nodes[g].c = Color::Red;
                    z = g;
                    continue;
                }

                // Case 2: z is an inner child with zig-zag pattern
                // left rotate to get into case 3 shape
                //   g             g
                //    \             \
                //     p (red) =>    z (red)
                //    /               \
                //   z (red)           p (red)
                if Some(z) == self.nodes[p].l {
                    self.right_rotate(p);
                    z = p;
                    continue;
                }

                // Case 3: z and p swapped. right rotate + recolor to finalize balance
                //    g (black)              p (black)
                //     \                   /  \
                //      p (red)    =>     /    \
                //       \               /      \
                //        z (red)      g (red)   z (red)
                self.nodes[p].c = Color::Black;
                self.nodes[g].c = Color::Red;
                self.left_rotate(g);
            }
        }

        self.nodes[self.root.unwrap()].c = Color::Black;
    }

    fn height(&self, n: Option<usize>) -> u32 {
        n.map_or(0, |n| {
            1 + self
                .height(self.nodes[n].l)
                .max(self.height(self.nodes[n].r))
        })
    }

    fn print_tree(&self) {
        let col = 1usize << self.height(self.root); // root's column: 2^height
        let mut ids = self
            .root
            .map_or_else(VecDeque::default, |r| VecDeque::from([(r, col, col / 2)]));

        while !ids.is_empty() {
            let mut new_ids = VecDeque::new();
            let mut prev = 0;
            while let Some((n, col, off)) = ids.pop_front() {
                print!("{:>width$}", self.nodes[n].k, width = col - prev);
                if let Some(l) = self.nodes[n].l {
                    new_ids.push_back((l, col - off, off / 2)); // halve it
                }
                if let Some(r) = self.nodes[n].r {
                    new_ids.push_back((r, col + off, off / 2));
                }
                prev = col;
            }
            println!();
            ids = new_ids;
        }
    }
}

pub fn simulate() {
    let mut t = RedBlackTree {
        root: None,
        nodes: Vec::with_capacity(1024),
        free: Vec::with_capacity(1024),
    };

    // insert order to build out the tree below
    //
    //          4
    //      2       6
    //    1   3   5   7
    t.rb_insert(5);
    t.rb_insert(4);
    t.rb_insert(3);
    t.rb_insert(2);
    t.rb_insert(1);
    t.rb_insert(6);
    t.rb_insert(7);
    t.print_tree();
}
