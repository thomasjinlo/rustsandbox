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
    len: u32,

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

struct PieceTree {
    // piece tree attributes
    buffer: String,

    // rb tree attributes
    root: Option<usize>,
    pieces: Vec<Piece>,
    free: Vec<usize>,
}

impl PieceTree {
    fn new(capacity: usize) -> Self {
        Self {
            buffer: String::new(),

            root: None,
            pieces: Vec::with_capacity(capacity),
            free: Vec::with_capacity(capacity),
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
    fn rb_left_rotate(&mut self, x: PieceId) {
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

        // update y's weight to include x. No need to decrement
        // b's weight as it's still in the left subtree
        self.pieces[y].weight += self.pieces[x].weight + self.pieces[x].len;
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
    fn rb_right_rotate(&mut self, y: usize) {
        // set x
        let Some(x) = self.pieces[y].l else { return };

        // set b under y
        let b = self.pieces[x].r;
        self.pieces[y].l = b;
        if let Some(b) = b {
            self.pieces[b].p = Some(y);

            // update y's weight to include b. No need to change
            // x's weight as it's left subtree hasn't changed
            self.pieces[y].weight += self.pieces[b].weight + self.pieces[b].len;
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

    fn select(&self, id: Option<PieceId>, pos: u32) -> Option<PieceId> {
        // On first insert or insert to the front of text sequence
        id?;

        let id = id.unwrap();
        let start_pos = self.pieces[id].weight;
        let end_pos = start_pos + self.pieces[id].len;

        // Base case: Piece contains position
        if pos > start_pos && pos <= end_pos {
            return Some(id);
        }

        // search left
        if pos <= start_pos {
            return self.select(self.pieces[id].l, pos);
        }

        // search right - right subtree has localized weight weights
        // so decrement pos by weight + len of current piece
        self.select(self.pieces[id].r, pos - end_pos)
    }

    fn insert_piece(&mut self, pos: u32, start: u32, len: u32) -> PieceId {
        let mut maybe_parent_id = None;
        let mut maybe_id = self.root;

        while let Some(id) = maybe_id {
            maybe_parent_id = maybe_id;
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
            start,
            len,
            c: Color::Red,
            p: maybe_parent_id,
            l: None,
            r: None,
        };

        let id = match self.free.pop() {
            Some(id) => {
                self.pieces[id] = piece;
                id
            }
            None => {
                self.pieces.push(piece);
                self.pieces.len() - 1
            }
        };

        match maybe_parent_id {
            None => {
                self.root = Some(id);
                self.pieces[id].c = Color::Black;
            }
            Some(p) if pos <= self.pieces[p].pos => self.pieces[p].l = Some(id),
            Some(p) => self.pieces[p].r = Some(id),
        }

        id
    }

    // This is called on a piece that was split and had its len reduced.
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

    // Order statistics modified insert
    fn insert(&mut self, pos: u32, text: &str) {
        let len = text.len() as u32;
        let start = self.buffer.len() as u32;
        self.buffer.push_str(text);

        // Case: No piece found (on pos 0 or first insert)
        let maybe_id = self.select(self.root, pos);
        if maybe_id.is_none() {
            self.insert_piece(pos, start, len);
            return;
        }

        let id = maybe_id.unwrap();

        // Case: Found piece ends at pos and piece's slice ends at end of buffer
        //
        // This indicates the last node (far bottom right) and its span is at the
        // end of the buffer.

        if self.pieces[id].pos + self.pieces[id].len == pos
            && self.pieces[id].start + self.pieces[id].len == start
        {
            self.pieces[id].len += len;
            return;
        }

        // Last piece that cannot be appended to. Insert new node
        if self.pieces[id].pos + self.pieces[id].len == pos {
            self.insert_piece(pos, start, len);
            return;
        }

        // Case: Piece contains position (split piece)
        //
        // 1. Update piece len + ancestor weights
        let prev_len = self.pieces[id].len;
        let new_len = pos - self.pieces[id].pos;
        let tail_start = self.pieces[id].start + new_len;
        self.pieces[id].len = new_len;
        self.update_weights(id, prev_len - new_len);

        // 3. Insert new piece + fixup
        let id = self.insert_piece(pos, start, len);
        self.rb_fixup(id);

        // 5. Insert last piece + fixup
        let id = self.insert_piece(pos + len, tail_start, prev_len - new_len);
        self.rb_fixup(id);
    }

    // p = parent
    // g = grandparent
    // u = uncle
    fn rb_fixup(&mut self, mut z: usize) {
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
                    self.rb_left_rotate(p);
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
                self.rb_right_rotate(g);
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
                    self.rb_right_rotate(p);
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
                self.rb_left_rotate(g);
            }
        }

        self.pieces[self.root.unwrap()].c = Color::Black;
    }

    // fn print_tree(&self) {
    //     let col = 1usize << self.height(self.root); // root's column: 2^height
    //     let mut ids = self
    //         .root
    //         .map_or_else(VecDeque::default, |r| VecDeque::from([(r, col, col / 2)]));

    //     println!("PIECES COUNT {}", self.pieces.len());
    //     let root = self.root.unwrap();
    //     let l = self.pieces[root].l.unwrap();
    //     let r = self.pieces[root].r.unwrap();
    //     println!("root's left {} and right {}", l, r);

    //     while !ids.is_empty() {
    //         let mut new_ids = VecDeque::new();
    //         let mut prev = 0;
    //         while let Some((id, col, off)) = ids.pop_front() {
    //             let start = self.pieces[id].start as usize;
    //             let end = (self.pieces[id].start + self.pieces[id].len) as usize;
    //             let text = format!("'{}'", &self.buffer[start..end]);
    //             print!("{:>width$}", text, width = col - prev);
    //             if let Some(l) = self.pieces[id].l {
    //                 new_ids.push_back((l, col - off, off / 2)); // halve it
    //             }
    //             if let Some(r) = self.pieces[id].r {
    //                 new_ids.push_back((r, col + off, off / 2));
    //             }
    //             prev = col;
    //         }
    //         println!();
    //         ids = new_ids;
    //     }
    // }

    fn label(&self, id: usize) -> String {
        let p = &self.pieces[id];
        let t = &self.buffer[p.start as usize..(p.start + p.len) as usize];
        let t = t.replace('\n', "↵");
        if t.chars().count() > 30 {
            format!("'{}…'", t.chars().take(30).collect::<String>())
        } else {
            format!("'{}'", t)
        }
    }

    fn assign_cols(
        &self,
        id: Option<usize>,
        labels: &[String],
        cols: &mut [usize],
        cursor: &mut usize,
    ) {
        let Some(id) = id else { return };
        self.assign_cols(self.pieces[id].l, labels, cols, cursor);
        cols[id] = *cursor;
        *cursor += labels[id].chars().count() + 2; // 2-column gap
        self.assign_cols(self.pieces[id].r, labels, cols, cursor);
    }

    fn print_tree(&self) {
        let labels: Vec<String> = (0..self.pieces.len()).map(|i| self.label(i)).collect();
        let mut cols = vec![0; self.pieces.len()];
        self.assign_cols(self.root, &labels, &mut cols, &mut 0);

        let mut level: VecDeque<usize> = self.root.into_iter().collect();
        while !level.is_empty() {
            let mut next = VecDeque::new();
            let mut line = String::new();
            let mut width = 0;
            for id in level {
                line.push_str(&" ".repeat(cols[id] - width));
                line.push_str(&labels[id]);
                width = cols[id] + labels[id].chars().count();
                next.extend(self.pieces[id].l);
                next.extend(self.pieces[id].r);
            }
            println!("{line}");
            level = next;
        }
    }
}

pub fn simulate() {
    let mut tree = PieceTree::new(1024);

    tree.insert(0, "Hello World!"); // 12
    tree.insert(5, ", beautiful"); // 11 total 23
    tree.insert(23, "How"); // 3 total 26
    tree.insert(26, " are you doing?"); // 15 total 41
    tree.insert(41, " I'm doing great!"); // 17 total 58
    tree.insert(0, "Yo. "); // insert front

    // expect 4
    println!("number of nodes: {}", tree.pieces.len());
    tree.print_tree();
}
