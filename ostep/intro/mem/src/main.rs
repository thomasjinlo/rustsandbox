use std::{
    alloc::{Layout, alloc, handle_alloc_error},
    process,
    thread::sleep,
    time::Duration,
};

fn main() {
    let pid = process::id();
    unsafe {
        let layout = Layout::new::<u16>();
        let p = alloc(layout);
        if p.is_null() {
            handle_alloc_error(layout);
        }

        println!("({}) address pointed to by p: {:?}", pid, p);

        *p = 0;

        let mut i = 0;
        loop {
            if i == 10 {
                break;
            }

            println!("({}) p: {}", pid, *p);
            *p += 1;
            sleep(Duration::from_secs(1));

            i += 1;
        }
    }
}
