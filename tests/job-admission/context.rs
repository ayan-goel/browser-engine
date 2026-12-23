// The overlay adds only safe methods to the pinned wrapper. Nothing
// escapes the lock and no JS or Rust callback runs during a query.
unsafe extern "C" {
    fn be_queue_state(ctx: *mut qjs::JSContext, query: u32, count: u32) -> u32;
}

impl Ctx<'_> {
    fn be_queue(&self, query: u32, count: u32) -> u32 {
        // SAFETY: A live Ctx holds the runtime lock. The paired pinned C
        // function only reads or updates this runtime and retains no pointer.
        unsafe { be_queue_state(self.as_raw().as_ptr(), query, count) }
    }

    pub fn be_job_count(&self) -> u32 {
        self.be_queue(0, 0)
    }

    pub fn be_timer_count(&self) -> u32 {
        self.be_queue(1, 0)
    }

    pub fn be_refused(&self) -> bool {
        self.be_queue(2, 0) != 0
    }

    /// The first refusal dropped a job because its allocation failed.
    pub fn be_heap_refused(&self) -> bool {
        self.be_queue(2, 0) == 2
    }

    pub fn be_list_length(&self) -> u32 {
        self.be_queue(3, 0)
    }

    pub fn be_resize_timers(&self, count: usize) -> bool {
        self.be_queue(4, u32::try_from(count).unwrap_or(u32::MAX)) != 0
    }
}
