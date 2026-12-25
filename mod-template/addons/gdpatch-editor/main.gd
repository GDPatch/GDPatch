@tool
extends EditorPlugin

var _export_platform := GDPatchExportPlatform.new()
var _export_plugin := GDPatchExportPlugin.new()

const ExportedThings = preload("res://addons/gdpatch-editor/ffi.gd").ExportedThings

func _enter_tree():
	print("woof")

	add_export_platform(_export_platform)
	add_export_plugin(_export_plugin)
	
	print("bark bark")
	var buf = PackedByteArray([1, 2, 3])
	
	var thing = ExportedThings.new()
	print(thing)
	print(thing.balls())
	print(thing.test_fn(100, [1, 2, 3]))
	print(thing.balls())
	print(thing)

func _exit_tree():
	print("bye")

	remove_export_platform(_export_platform)
	remove_export_plugin(_export_plugin)
