use std::collections::BTreeSet;

#[cfg(target_os = "macos")]
mod core_audio {
    use std::ffi::c_void;
    use std::ptr;

    const SYSTEM: u32 = 1;
    const GLOBAL_SCOPE: u32 = u32::from_be_bytes(*b"glob");
    const MAIN_ELEMENT: u32 = 0;
    const PROCESSES: u32 = u32::from_be_bytes(*b"prs#");
    const IS_RECORDING: u32 = u32::from_be_bytes(*b"piri");
    const NUMBER_BYTES: u32 = 4;

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[link(name = "CoreAudio", kind = "framework")]
    unsafe extern "C" {
        fn AudioObjectGetPropertyDataSize(
            object: u32,
            address: *const Address,
            qualifier_bytes: u32,
            qualifier: *const c_void,
            bytes: *mut u32,
        ) -> i32;
        fn AudioObjectGetPropertyData(
            object: u32,
            address: *const Address,
            qualifier_bytes: u32,
            qualifier: *const c_void,
            bytes: *mut u32,
            data: *mut c_void,
        ) -> i32;
    }

    const fn address_of(selector: u32) -> Address {
        Address {
            selector,
            scope: GLOBAL_SCOPE,
            element: MAIN_ELEMENT,
        }
    }

    fn read(object: u32, selector: u32, numbers: &mut [u32]) -> Option<usize> {
        let mut bytes = u32::try_from(numbers.len())
            .ok()?
            .checked_mul(NUMBER_BYTES)?;
        let status = unsafe {
            AudioObjectGetPropertyData(
                object,
                &address_of(selector),
                0,
                ptr::null(),
                &mut bytes,
                numbers.as_mut_ptr().cast(),
            )
        };
        (status == 0).then_some(usize::try_from(bytes / NUMBER_BYTES).ok()?)
    }

    fn processes() -> Option<Vec<u32>> {
        let mut bytes = 0;
        let status = unsafe {
            AudioObjectGetPropertyDataSize(
                SYSTEM,
                &address_of(PROCESSES),
                0,
                ptr::null(),
                &mut bytes,
            )
        };
        if status != 0 {
            return None;
        }
        let mut listed = vec![0; usize::try_from(bytes / NUMBER_BYTES).ok()?];
        let read = read(SYSTEM, PROCESSES, &mut listed)?;
        listed.truncate(read);
        Some(listed)
    }

    fn is_recording(process: u32) -> bool {
        let mut recording = [0];
        read(process, IS_RECORDING, &mut recording).is_some() && recording != [0]
    }

    pub(super) fn recorders() -> Option<Vec<u32>> {
        let recording = processes()?.into_iter().filter(|each| is_recording(*each));
        Some(recording.collect())
    }
}

#[cfg(target_os = "macos")]
pub(super) fn recorders() -> Option<BTreeSet<u32>> {
    core_audio::recorders().map(BTreeSet::from_iter)
}

#[cfg(not(target_os = "macos"))]
pub(super) const fn recorders() -> Option<BTreeSet<u32>> {
    None
}
