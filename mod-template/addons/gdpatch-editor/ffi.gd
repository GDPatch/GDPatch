class ExportedThings:
	var _ptr: int
	
	func _init(ptr: int = 0) -> void:
		if ptr == 0:
			ptr = GDPatchFFI.alloc_12fa7992b6d8a012()
		
		self._ptr = ptr
	
	func _notification(what: int) -> void:
		if what == NOTIFICATION_PREDELETE:
			GDPatchFFI.free_12fa7992b6d8a012(self._ptr)
			self._ptr = 0
	
	func _to_string() -> String:
		return "ExportedThings@0x%016ux" % self._ptr
	
	static func test_fn(arg0: int, arg1: PackedByteArray) -> int:
		var __ret: = GDPatchFFI.call_a9649c98b6811b9b(
			arg0, 
			arg1, 
		)
		return __ret
	
