extends SceneTree

const GAME = preload("res://scenes/main.tscn")
const STEP := 1.0 / 30.0
var game: Node
var destination := ProjectSettings.globalize_path("res://../target/showcase_v08").simplify_path()
var captured := 0

func _initialize() -> void:
	create_timer(480.0).timeout.connect(func(): quit(1))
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
	Engine.time_scale = 2.0
	game._toggle_mute()
	game.mouse = Vector2(-1000, -1000)
	for i in range(1,5):
		game.save.commit(game.save.journal.record_clear("1-%d" % i, 4))
	game.shell.buttons.stages.pressed.emit()
	if game.shell.LEVELS.all(func(id): return game.shell.buttons.has(id)):
		await _capture("01_stage_select_10nodes")
	for i in range(5,10):
		game.save.commit(game.save.journal.record_clear("1-%d" % i, 4))
	for id in ["1-4","1-5","1-10"]:
		game.start_stage(id)
		game.next_button.pressed.emit()
		var action_captured := false
		for frame in 4000:
			if id == "1-5" and frame < 180:
				# Let the opening queue reach the middle of the lane before bowling.
				game.bridge.advance(8.0/120.0)
			else:
				game.bridge.advance_showcase(8)
			game.elapsed += 8.0/120.0
			await process_frame
			for enemy_id in game.flashes.keys():
				if game.flashes[enemy_id] < game.elapsed:
					game.flashes.erase(enemy_id)
			game.effects = game.effects.filter(func(e): return e.until > game.elapsed)
			game._refresh_model()
			game._drain_events()
			var state: Dictionary = game.model
			if id == "1-4" and state.cauldron.fill >= 30 and state.cauldron.brew_ticks > 240:
				await _capture("02_1_4_cauldron_brew")
				break
			if id == "1-5" and _bowling_impact(state):
				await _capture("03_1_5_bowling_conveyor")
				break
			if id == "1-10" and not action_captured and state.monsters.any(func(m): return m.kind == 6 and m.pos[0] < 424) and state.monsters.filter(func(m): return m.kind == 5).size() >= 2:
				await _capture("04_1_10_harvest_night_finale")
				action_captured = true
			if state.stage == "Result":
				if id == "1-10" and state.phase == game.VICTORY:
					await _capture("05_spring_chapter_clear")
				break
	game.queue_free()
	await process_frame
	print("Showcase: %d / 5 rendered PNGs" % captured)
	quit(0 if captured == 5 else 1)

func _bowling_impact(state: Dictionary) -> bool:
	var boars: Array = state.monsters.filter(func(m): return m.kind == 1 and m.pos[0] < 430)
	if state.cards.size() < 3 or boars.size() < 2:
		return false
	for fruit in state.bodies:
		if fruit.rolling and boars.any(func(m): return m.pos[0] < 415 and absf(m.pos[0]-fruit.pos[0]) < 30):
			return true
	return false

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
