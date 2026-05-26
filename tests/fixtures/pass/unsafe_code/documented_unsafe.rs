// This file should pass unsafe discipline checks

fn safe_wrapper() {
    let mut value = 42;
    let ptr = &mut value as *mut i32;
    
    // Minimal unsafe block with SAFETY comment
    // SAFETY: ptr is valid and aligned, derived from a mutable reference
    unsafe {
        *ptr = 100;
    }
    
    println!("{}", value);
}

/// # Safety
/// 
/// Caller must ensure that `ptr` is valid, properly aligned,
/// and points to an initialized value of type T.
unsafe fn read_ptr<T>(ptr: *const T) -> T 
where
    T: Copy,
{
    *ptr
}

fn minimal_unsafe_scope() {
    let data = vec![1, 2, 3];
    let ptr = data.as_ptr();
    
    // Keep safe operations outside unsafe
    let index = 1;
    
    // SAFETY: index is within bounds (1 < 3)
    let value = unsafe { *ptr.add(index) };
    
    println!("{}", value);
}
