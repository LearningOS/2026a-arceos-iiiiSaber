#![no_std]

use allocator::{BaseAllocator, ByteAllocator, PageAllocator};



const MAX_FREE_REGIONS : usize = 100_usize;

pub struct ContiguousRegion<const SIZE: usize> {
    start: usize,
    end: usize,
    b_pos: usize,
    p_pos: usize,
    b_counter: usize,
}


fn rounded_up(value: usize, align: usize) -> usize {
    let padding = (align - value % align) % align;
    return value + padding;
}

fn rounded_down(value: usize, align: usize) -> usize {
    let padding = value % align;
    return value - padding;
}

impl<const SIZE: usize> ContiguousRegion<SIZE> {
    fn check_free_btyes(&self, size: usize, align: usize) -> bool {
        // round up w.r.t alignmetn
        let aligned_start = rounded_up(self.b_pos, align);

        assert!(size % align == 0);

        aligned_start + size < self.p_pos
    }

    fn check_free_pages(&self, size:usize, align: usize) -> bool {
        let aligned_start = rounded_down(self.p_pos, align);
        assert!(size % align == 0);

        self.b_pos <= aligned_start - size
    }
    
    fn check_vaild_ptr(&self, ptr: usize) -> bool {
        self.start <= ptr && ptr < self.end
    }
}

/// Early memory allocator
/// Use it before formal bytes-allocator and pages-allocator can work!
/// This is a double-end memory range:
/// - Alloc bytes forward
/// - Alloc pages backward
///
/// [ bytes-used | avail-area | pages-used ]
/// |            | -->    <-- |            |
/// start       b_pos        p_pos       end
///
/// For bytes area, 'count' records number of allocations.
/// When it goes down to ZERO, free bytes-used area.
/// For pages area, it will never be freed!
pub struct EarlyAllocator<const SIZE: usize> {
    regions: [Option<ContiguousRegion<SIZE>>; MAX_FREE_REGIONS],
}

impl<const SIZE: usize> EarlyAllocator<SIZE> {
    pub const fn new() -> Self {
        Self {
            regions: [const {None}; MAX_FREE_REGIONS],
        }
    }
}

impl<const SIZE: usize> BaseAllocator for EarlyAllocator<SIZE> {
    fn init(&mut self, start: usize, size: usize) {
        let end: usize = start + size;
        self.regions[0] = Some(ContiguousRegion {
            start: start,
            end: end,
            b_pos : start,
            p_pos : end,
            b_counter : 0,
        })
    }

    fn add_memory(&mut self, start: usize, size: usize) -> allocator::AllocResult {

        let slot = self
                                                                .regions
                                                                .iter_mut()
                                                                .find(|x| x.is_none())
                                                                .ok_or(allocator::AllocError::NoMemory)?;
        let end: usize = start.checked_add(size).ok_or(allocator::AllocError::InvalidParam)?;
        *slot = Some(ContiguousRegion::<SIZE> {
            start: start,
            end: end,
            b_pos : start,
            p_pos : end,
            b_counter: 0,
        });
        Ok(())
    }
}

impl<const SIZE: usize> ByteAllocator for EarlyAllocator<SIZE> {
    fn alloc(
        &mut self,
        layout: core::alloc::Layout,
    ) -> allocator::AllocResult<core::ptr::NonNull<u8>> {
        let region: &mut ContiguousRegion<SIZE>= self.regions.iter_mut().flatten()
            .find(|x| {
                x.check_free_btyes(layout.size(), layout.align())
            }).ok_or(allocator::AllocError::NoMemory)?;

        let start = rounded_up(region.b_pos, layout.align());
        region.b_pos = layout.size() + start;
        region.b_counter += 1;
        Ok(core::ptr::NonNull::new(start as *mut u8).unwrap())
    }

    fn dealloc(&mut self, pos: core::ptr::NonNull<u8>, layout: core::alloc::Layout) {

        let addr = pos.as_ptr() as usize;
        // we first find the region
        for region in self.regions.iter_mut().flatten() {
            if region.check_vaild_ptr(addr) {
                // Update this region's count and reset its byte cursor if needed.
                region.b_counter -= 1;
                if region.b_counter == 0_usize {
                    region.b_pos = region.start;
                }
                return;
            }
        }
    }

    fn total_bytes(&self) -> usize {
        self.regions
            .iter()
            .flatten()
            .map(|region| region.p_pos - region.start)
            .sum()
    }

    fn used_bytes(&self) -> usize {
        self.regions
            .iter()
            .flatten()
            .map(|region| region.b_pos - region.start)
            .sum()
    }

    fn available_bytes(&self) -> usize {
        self.regions
            .iter()
            .flatten()
            .map(|region| region.p_pos - region.b_pos)
            .sum()
    }
}

impl<const SIZE: usize> PageAllocator for EarlyAllocator<SIZE> {
    const PAGE_SIZE: usize = SIZE;

    fn alloc_pages(
        &mut self,
        num_pages: usize,
        align_pow2: usize,
    ) -> allocator::AllocResult<usize> {
        let size = num_pages * Self::PAGE_SIZE;
        let region: &mut ContiguousRegion<SIZE>= self.regions
            .iter_mut()
            .flatten()
            .find(|x: &&mut ContiguousRegion<SIZE>| {
                x.check_free_pages(size, align_pow2)
            }).ok_or(allocator::AllocError::NoMemory)?;

        let start = rounded_down(region.p_pos, align_pow2);
        region.p_pos =  start - size;
        Ok(region.p_pos)
    }

    fn dealloc_pages(&mut self, pos: usize, num_pages: usize) {
    }

    fn total_pages(&self) -> usize {
        self.used_pages() + self.available_pages()
    }

    fn used_pages(&self) -> usize {
        let page_size = Self::PAGE_SIZE;
        self.regions
            .iter()
            .flatten()
            .map(|region| region.end / page_size - region.p_pos / page_size)
            .sum()
    }

    fn available_pages(&self) -> usize {
        let page_size = Self::PAGE_SIZE;
        self.regions
            .iter()
            .flatten()
            .map(|region| {
                let first_page = region.b_pos.div_ceil(page_size);
                let end_page = region.p_pos / page_size;
                end_page.saturating_sub(first_page)
            })
            .sum()
    }
}
