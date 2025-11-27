use std::marker::PhantomData;
use std::ptr::NonNull;

struct RcInner<T> {
    value: T,
    ref_count: usize,
}

pub struct MyRc<T> {
    // raw pointer to the data on the heap
    ptr: NonNull<RcInner<T>>,
    _marker: PhantomData<RcInner<T>>,
}
