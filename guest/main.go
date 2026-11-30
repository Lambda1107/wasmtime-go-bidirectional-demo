package main

import (
	"fmt"
	"unsafe"
)

//go:wasmimport env host_log
func hostLog(ptr uint32, len uint32)

// log sends a message to the host via the imported host_log function.
// The string bytes live in the guest's linear memory; the host reads
// them back using the (ptr, len) pair.
func log(msg string) {
	b := []byte(msg)
	if len(b) == 0 {
		return
	}
	hostLog(uint32(uintptr(unsafe.Pointer(&b[0]))), uint32(len(b)))
}

//export add
func add(a, b int32) int32 {
	log("[guest called hostlog] add called")
	fmt.Println("[guest called fmt.Print]")
	return a + b
}

func main() {}
