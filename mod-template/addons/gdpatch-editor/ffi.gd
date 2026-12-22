class ExportedThings:
		var _ptr: int
		
		func _init(ptr: int = 0) -> void:
				if ptr == 0:
						ptr = GDPatchFFI.alloc_8ae721c9734431d5()
				
				self._ptr = ptr
		
		func _notification(what: int) -> void:
				if what == NOTIFICATION_PREDELETE:
						GDPatchFFI.free_8ae721c9734431d5(self._ptr)
						self._ptr = 0
		
		static func test_fn(arg0: int, arg1: PackedByteArray) -> int:
				var __ret: = GDPatchFFI.call_001ad5c0bc3ceceb(
						arg0, 
						arg1, 
				)
				return __ret
