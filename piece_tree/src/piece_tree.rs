use std::collections::VecDeque;

#[derive(PartialEq)]
enum Color {
    Red,
    Black,
}

type PieceId = usize;

struct Piece {
    // piece tree attributes
    pos: u32,
    weight: u32,
    start: u32,
    length: u32,

    // rb tree attributes
    c: Color,

    // TODO: Use sentinel nil values instead of options
    // create a nil piece in pos 0 in pieces vector
    // set weight to 0 and only use it for parent of root
    // and all leaf nodes
    p: Option<usize>,
    l: Option<usize>,
    r: Option<usize>,
}

impl Piece {
    fn contains(&self, pos: u32) -> bool {
        self.weight < pos && pos <= self.weight + self.length
    }
}

struct PieceTree {
    // piece tree attributes
    buffer: String,

    // rb tree attributes
    root: Option<usize>,
    pieces: Vec<Piece>,
    free: Vec<usize>,
}

impl PieceTree {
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
        let Some(y) = self.pieces[x].r else { return };

        // set b under x
        let b = self.pieces[y].l;
        self.pieces[x].r = b;
        if let Some(b) = b {
            self.pieces[b].p = Some(x);
        }

        // set y's parent to x's parent
        let p = self.pieces[x].p;
        self.pieces[y].p = p;

        // set x under y
        self.pieces[y].l = Some(x);
        self.pieces[x].p = Some(y);

        match p {
            None => self.root = Some(y),
            Some(p) if self.pieces[p].l == Some(x) => self.pieces[p].l = Some(y),
            Some(p) => self.pieces[p].r = Some(y),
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
        let Some(x) = self.pieces[y].l else { return };

        // set b under y
        let b = self.pieces[x].r;
        self.pieces[y].l = b;
        if let Some(b) = b {
            self.pieces[b].p = Some(y);
        }

        // set x's parent to y's parent
        let p = self.pieces[y].p;
        self.pieces[x].p = p;

        // set y under x
        self.pieces[x].r = Some(y);
        self.pieces[y].p = Some(x);

        match p {
            None => self.root = Some(x),
            Some(p) if self.pieces[p].l == Some(y) => self.pieces[p].l = Some(x),
            Some(p) => self.pieces[p].r = Some(x),
        }
    }

    fn search(&self, n: usize, pos: u32) -> usize {
        if self.pieces[n].contains(pos) {
            return n;
        } else if self.pieces[n].weight >= pos {
            return self.search(self.pieces[n].l.unwrap(), pos);
        } else {
            return self.search(
                self.pieces[n].r.unwrap(),
                pos - (self.pieces[n].weight + self.pieces[n].length),
            );
        }
    }

    fn select_by_pos(&self, id: Option<PieceId>, pos: u32) -> Option<PieceId> {
        // On first insert or insert to the front of text sequence
        if id.is_none() {
            return None;
        };

        let id = id.unwrap();
        let start_pos = self.pieces[id].weight;
        let end_pos = start_pos + self.pieces[id].length;

        // Base case: Piece contains position
        if pos > start_pos && pos <= end_pos {
            return Some(id);
        }

        // search left
        if pos <= start_pos {
            return self.select_by_pos(self.pieces[id].l, pos);
        }

        // search right - right subtree has localized weight weights
        // so decrement pos by weight + length of current piece
        self.select_by_pos(self.pieces[id].r, pos - end_pos)
    }

    fn insert_piece(&mut self, pos: u32, len: u32) -> PieceId {
        let mut parent_id = None;
        let mut maybe_id = self.root;

        while let Some(id) = maybe_id {
            parent_id = maybe_id;
            if pos < self.pieces[id].pos {
                self.pieces[id].weight += 1;
                maybe_id = self.pieces[id].l;
            } else {
                maybe_id = self.pieces[id].r;
            }
        }

        let piece = Piece {
            pos,
            weight: 0,
            start: self.buffer.len() as u32,
            length: len,
            c: Color::Red,
            p: parent_id,
            l: None,
            r: None,
        };

        match self.free.pop() {
            Some(id) => {
                self.pieces[id] = piece;
                id
            },
            None => {
                self.pieces.push(piece);
                self.pieces.len() - 1
            }
        }
    }

    // This is called on a piece that was split and had its length reduced.
    // Only call this on the original piece and not the new piece that contains
    // the segment of the remaining text.
    //
    // Walks up the tree and decrements the weight of the parents
    fn update_weights(&mut self, id: PieceId, loss: u32) {
        let maybe_id = self.pieces[id].p;
        while let Some(id) = maybe_id {
            // pun intended
            self.pieces[id].weight -= loss;
        }
    }

    fn rb_insert(&mut self, pos: u32, text: &str) {
        // Order statistics modified insert
        //
        // 1. Find piece
        //
        // Case: Found - pos is not end of buffer (split piece)
        //
        // 1. Reduce piece's length to piece.pos - pos
        // 2. Update ancestor weights
        // 3. Insert new piece
        // 4. Fixup
        // 5. Insert last piece
        // 6. Fixup
        //
        // Case: No piece (on pos 0 or first insert)
        //
        // 1. Insert new piece
        // 2. Fixup
        //
        // Case: Found piece ends at pos and piece's slice ends at end of buffer
        //
        // 1. Increment piece.length by text length
        let maybe_id = self.select_by_pos(self.root, pos);
        if maybe_id.is_none() {
            self.insert_piece(pos, text.len() as u32);
            return;
        }


        let start = self.buffer.len();
        self.buffer.push_str(text);
        let n = text.len();

        if let Some(root) = self.root {
            let piece = self.search(root, pos);
        }

        let z = self.insert(k);
        let mut parent = None;
        let mut current = self.root;

        // find z's parent
        while let Some(x) = current {
            parent = Some(x);
            current = match self.pieces[z].k < self.pieces[x].k {
                true => self.pieces[x].l,
                false => self.pieces[x].r,
            };
        }

        // set z's parent
        self.pieces[z].p = parent;
        match parent {
            None => self.root = Some(z),
            Some(p) if self.pieces[z].k < self.pieces[p].k => self.pieces[p].l = Some(z),
            Some(p) => self.pieces[p].r = Some(z),
        }

        self.rb_insert_fixup(z);
    }

    // p = parent
    // g = grandparent
    // u = uncle
    fn rb_insert_fixup(&mut self, mut z: usize) {
        while let Some(p) = self.pieces[z].p {
            if self.pieces[p].c != Color::Red {
                break;
            }
            let g = self.pieces[p].p.unwrap();

            if self.pieces[g].l == Some(p) {
                let u = self.pieces[g].r;

                // Case 1: red uncle. Recolor and move up.
                if let Some(u) = u.filter(|&u| self.pieces[u].c == Color::Red) {
                    self.pieces[p].c = Color::Black;
                    self.pieces[u].c = Color::Black;
                    self.pieces[g].c = Color::Red;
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
                if Some(z) == self.pieces[p].r {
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
                self.pieces[p].c = Color::Black;
                self.pieces[g].c = Color::Red;
                self.right_rotate(g);
            } else {
                let u = self.pieces[g].l;

                // Case 1: red uncle. Recolor and move up.
                if let Some(u) = u.filter(|&u| self.pieces[u].c == Color::Red) {
                    self.pieces[p].c = Color::Black;
                    self.pieces[u].c = Color::Black;
                    self.pieces[g].c = Color::Red;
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
                if Some(z) == self.pieces[p].l {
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
                self.pieces[p].c = Color::Black;
                self.pieces[g].c = Color::Red;
                self.left_rotate(g);
            }
        }

        self.pieces[self.root.unwrap()].c = Color::Black;
    }

    fn height(&self, n: Option<usize>) -> u32 {
        n.map_or(0, |n| {
            1 + self
                .height(self.pieces[n].l)
                .max(self.height(self.pieces[n].r))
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
                print!("{:>width$}", self.pieces[n].k, width = col - prev);
                if let Some(l) = self.pieces[n].l {
                    new_ids.push_back((l, col - off, off / 2)); // halve it
                }
                if let Some(r) = self.pieces[n].r {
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
    let mut t = PieceTree {
        buffer: String::new(),
        root: None,
        pieces: Vec::with_capacity(1024),
        free: Vec::with_capacity(1024),
    };
}
