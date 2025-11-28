fn main() {
    println!("1. Creating MyRc");
    let a = my_smart_pointer::MyRc::new(String::from("Rust Magic"));
    println!("   > Count: {}", a.strong_count());

    {
        println!("2. Cloning 'a' into 'b'");
        let b = a.clone();
        println!("   > Count: {}", a.strong_count());

        println!("3. 'b' is about to go out of scope...");
    } // 'b' dies here. Drop should run and decrement count.

    println!("4. Back to outer scope");
    println!("   > Count: {}", a.strong_count());

    println!("5. 'a' is about to go out of scope...");
} // 'a' dies here. Count hits 0. Heap memory deleted.

mod my_smart_pointer {
    use std::marker::PhantomData;
    use std::ptr::NonNull;

    struct RcInner<T> {
        data: T,
        ref_counter: usize,
    }

    pub struct MyRc<T> {
        ptr: NonNull<RcInner<T>>,
        _marker: PhantomData<RcInner<T>>,
    }

    impl<T> MyRc<T> {
        pub fn new(d: T) -> Self {
            let inner = RcInner {
                data: d,
                ref_counter: 1,
            };

            let heap_box = Box::new(inner);

            let raw_ptr = Box::into_raw(heap_box);

            let ptr = unsafe { NonNull::new_unchecked(raw_ptr) };

            MyRc {
                ptr,
                _marker: PhantomData,
            }
        }

        pub fn strong_count(&self) -> usize {
            let data = unsafe { self.ptr.as_ref() };

            data.ref_counter
        }
    }

    impl<T> Clone for MyRc<T> {
        fn clone(&self) -> Self {
            unsafe {
                let ptr = self.ptr.as_ptr();

                (*ptr).ref_counter += 1;

                MyRc {
                    ptr: self.ptr,
                    _marker: PhantomData,
                }
            }
        }
    }

    impl<T> Drop for MyRc<T> {
        fn drop(&mut self) -> () {
            unsafe {
                let ptr = self.ptr.as_ptr();

                (*ptr).ref_counter -= 1;

                if ((*ptr).ref_counter == 0) {
                    let box_heap = Box::from_raw(ptr);
                }
                ()
            }
        }
    }
}
