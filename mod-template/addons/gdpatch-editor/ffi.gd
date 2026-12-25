class ExportedThings:
	var _ptr: int
	
	func _init(ptr: int = 0) -> void:
		if ptr == 0:
			ptr = GDPatchFFI.alloc_9e12ecf88db7bfef()
		
		self._ptr = ptr
	
	func _notification(what: int) -> void:
		if what == NOTIFICATION_PREDELETE:
			GDPatchFFI.free_9e12ecf88db7bfef(self._ptr)
			self._ptr = 0
	
	func _to_string() -> String:
		return "ExportedThings@0x%016ux" % self._ptr
	
	func test_fn(arg0: int, arg1: PackedByteArray) -> int:
		var __ret: = GDPatchFFI.call_168dc973cafd2db7(
			self._ptr, 
			arg0, 
			arg1, 
		)
		return __ret
	func balls() -> String:
		var __ret: = GDPatchFFI.call_c63a6812a34cacce(
			self._ptr, 
		)
		return __ret.get_string_from_utf8()
	
