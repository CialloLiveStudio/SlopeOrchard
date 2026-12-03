extends SceneTree

const GAME = preload("res://scenes/main.tscn")
const STEP := 1.0 / 30.0
var game: Node
var destination := ProjectSettings.globalize_path("res://../target/showcase_v071").simplify_path()
var captured := 0

func _initialize() -> void:
	create_timer(30.0).timeout.connect(func(): quit(1))
	call_deferred("_run")

func _run() -> void:
	if DisplayServer.get_name() == "headless" or DirAccess.make_dir_recursive_absolute(destination) != OK:
		push_error("Showcase needs a rendered viewport and a writable output directory")
		quit(1)
		return
	game = GAME.instantiate()
	game.persistent = false
	root.gui_disable_input = true
	root.add_child(game)
	game.set_process(false)
	game._toggle_mute()
	game.mouse = Vector2(-1000, -1000)
	for stage in ["t1", "t2", "t3"]:
		game.save.commit(game.save.journal.record_clear(stage, 4))

	game.shell.buttons.stages.pressed.emit()
	var route: Array = game.shell.buttons.keys().filter(func(id): return id.begins_with("t") and id != "test")
	if route == ["t1", "t2", "t3", "t4"] and not game.shell.buttons.t4.disabled:
		await _capture("01_stage_select_4nodes")
	else:
		push_error("Expected four campaign stops with T4 available")

	game.shell.buttons.t4.pressed.emit()
	game.lulucy_button.pressed.emit()
	game.next_button.pressed.emit()
	for frame in 2100:
		_defend()
		game.bridge.advance(STEP)
		game.elapsed += STEP
		game.effects = game.effects.filter(func(effect): return effect.until > game.elapsed)
		game._refresh_model()
		game._drain_events()
		if game.model.level_id == "t4" and game.model.wave == game.model.wave_count and game.huge_wave_label.visible:
			await _capture("02_huge_wave_banner")
			break
		if game.model.stage == "Result":
			break
	if captured < 2:
		push_error("Showcase did not capture both required frames")

	game.queue_free()
	await process_frame
	print("Showcase: %d / 2 rendered PNGs" % captured)
	quit(0 if captured == 2 else 1)

func _defend() -> void:
	var state: Dictionary = game.model
	for spec in [[2, 3], [4, 2], [1, 1], [5, 0], [3, 1]]:
		if state.slots[spec[0]] == null:
			game.bridge.plant_seed_card(spec[1], spec[0])
	for slot in state.slots.size():
		var fruit = state.slots[slot]
		var cut_x: float = state.slot_x[slot] + 10.0
		if fruit != null and fruit.type == "fruit" and fruit.stage > 0 and state.monsters.any(func(m): return absf(m.pos[0] - cut_x) < 24.0):
			game.bridge.cut_fruit(slot)

func _capture(stem: String) -> void:
	game.world.queue_redraw()
	await process_frame
	await RenderingServer.frame_post_draw
	var frame := root.get_texture().get_image()
	var path := destination.path_join(stem + ".png")
	if frame == null or frame.get_size() != Vector2i(480, 270) or frame.save_png(path) != OK:
		push_error("Capture failed: " + stem)
		return
	captured += 1
	print(stem, " ", frame.get_size(), " ", FileAccess.get_size(path), " bytes")
