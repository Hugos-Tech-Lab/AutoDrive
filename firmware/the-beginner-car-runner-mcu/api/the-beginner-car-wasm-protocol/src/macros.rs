#[macro_export]
macro_rules! define_wasm_api {
    (
        $(
            $(#[$meta:meta])*
            fn $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:tt)?;
        )*
    ) => {
        #[cfg(target_arch = "wasm32")]
        pub mod guest {
            mod raw {
                #[link(wasm_import_module = "host")]
                #[allow(improper_ctypes)]
                unsafe extern "C" {
                    $(
                        pub fn $name($($arg: $ty),*) $(-> $ret)?;
                    )*
                }
            }

            $(
                $(#[$meta])*
                #[inline]
                pub fn $name($($arg: $ty),*) $(-> $ret)? {
                    unsafe { raw::$name($($arg),*) }
                }
            )*
        }

        #[cfg(not(target_arch = "wasm32"))]
        pub mod host {
            use core::ffi::c_void;

            pub struct FunctionDefinition {
                pub f_name: &'static str,
                pub f_pointer: *mut c_void,
            }

            pub trait WasmExports {
                $(
                    $crate::__define_host_fn!(
                        $(#[$meta])*
                        fn $name($($arg: $ty),*) $(-> $ret)?;
                    );
                )*
            }

            // Returns a static slice, removing the need for a Vec/Allocator
            pub fn host_functions<T: WasmExports>() -> &'static [FunctionDefinition] {
                &[
                    $(
                        FunctionDefinition {
                            f_name: stringify!($name),
                            f_pointer: T::$name as *const () as *mut c_void,
                        }
                    ),*
                ]
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __define_host_fn {
    (
        $(#[$meta:meta])*
        fn $name:ident($($arg:ident: $ty:ty),*) -> ($($ret:ty),+ $(,)?);
    ) => {
        $(#[$meta])*
        unsafe extern "C" fn $name(
            exec_env: *mut core::ffi::c_void,
            out: *mut ($($ret),+),
            $($arg: $ty),*
        );
    };

    (
        $(#[$meta:meta])*
        fn $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;
    ) => {
        $(#[$meta])*
        unsafe extern "C" fn $name(
            exec_env: *mut core::ffi::c_void,
            $($arg: $ty),*
        ) -> $ret;
    };

    (
        $(#[$meta:meta])*
        fn $name:ident($($arg:ident: $ty:ty),*);
    ) => {
        $(#[$meta])*
        unsafe extern "C" fn $name(
            exec_env: *mut core::ffi::c_void,
            $($arg: $ty),*
        );
    };
}
