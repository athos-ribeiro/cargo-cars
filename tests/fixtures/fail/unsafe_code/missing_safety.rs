// This file should FAIL unsafe discipline checks

fn no_safety_comment() {
    let mut value = 42;
    let ptr = &mut value as *mut i32;
    
    // VIOLATION: Missing SAFETY comment
    unsafe {
        *ptr = 100;
    }
}

// VIOLATION: Missing Safety documentation
unsafe fn undocumented_unsafe<T>(ptr: *const T) -> T 
where
    T: Copy,
{
    *ptr
}

fn large_unsafe_block() {
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let ptr = data.as_ptr();
    
    // VIOLATION: Too large unsafe block - should be split
    unsafe {
        let a = *ptr.add(0);
        let b = *ptr.add(1);
        let c = *ptr.add(2);
        let d = *ptr.add(3);
        let e = *ptr.add(4);
        let f = *ptr.add(5);
        let g = *ptr.add(6);
        let h = *ptr.add(7);
        let i = *ptr.add(8);
        let j = *ptr.add(9);
        println!("{} {} {} {} {} {} {} {} {} {}", a, b, c, d, e, f, g, h, i, j);
    }
}

fn unnecessary_unsafe() {
    // VIOLATION: Unsafe block not needed for safe code
    unsafe {
        let x = 42;
        println!("{}", x);
    }
}
