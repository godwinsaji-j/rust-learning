fn main() {
    let a = 10;
    let result = a + stack_only(a); //does a 10 + 110
    print!("The result is {}", result);
}

fn stack_only(b:i32) -> i32 {
    let c = 20;
    return b + c + stack_heap_smart_pointer(); // 10 + 20 + 70 -> returns 100
}

fn stack_heap_smart_pointer()  -> i32 {
    let d = 30;
    let e = Box::new(40);
    return d + (*e); // 30 + 40 -> returns 70 & destroys smart pointer without manual deallocation
}

//Output
//The result is 110