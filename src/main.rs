fn main() {
    let my_ptr = my_smart_pointer::MyRc::new(String::from("Hello, Rust!"));
    let b = my_ptr.clone();
    println!("Initital count: {}", my_ptr.strong_count());
}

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
}
