@tool
extends EditorPlugin

var _export_platform := GDPatchExportPlatform.new()
var _export_plugin := GDPatchExportPlugin.new()

func _enter_tree():
	print("woof")

	add_export_platform(_export_platform)
	add_export_plugin(_export_plugin)
	
	print("bark bark")
	var buf = PackedByteArray([1, 2, 3])
	var result = GDPatchFFI.test_fn(10, buf)
	print(result)

func _exit_tree():
	print("bye")

	remove_export_platform(_export_platform)
	remove_export_plugin(_export_plugin)
