package asic_go

/*
#include "asic_rs_ffi.h"
*/
import "C"

import "runtime"

// Version returns the asic-rs-ffi library version (static string; no free needed).
func Version() string {
	return C.GoString(C.asic_rs_version())
}

// ConfigureFirmwareCache sets the process-wide firmware download cache.
// An empty directory uses memory. A zero maxBytes disables retention between
// calls. Call this before the first cached download; later calls return an error.
func ConfigureFirmwareCache(directory string, maxBytes uint64) error {
	var dir *C.char
	if directory != "" {
		cs, err := cString(directory)
		if err != nil {
			return err
		}
		defer freeGoCString(cs)
		dir = cs
	}
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	if C.asic_rs_configure_firmware_cache(dir, C.uint64_t(maxBytes)) != 0 {
		return lastError()
	}
	return nil
}
