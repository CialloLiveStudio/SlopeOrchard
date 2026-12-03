extends SceneTree

const GAME = preload("res://scenes/main.tscn")
const STEP := 1.0 / 30.0
var game: Node
var destination := ProjectSettings.globalize_path("res://../target/showcase_v07").simplify_path()
var captured := 0

func _initialize() -> void:
	call_deferred("_run")

func _run() -> void:
	if DisplayServer.get_name() == "headless" or DirAccess.make_dir_recursive_absolute(destination) != OK:
		quit(1)
		return
	game = GAME.instantiate()
	game.persistent = false
	root.gui_disable_input = true
	root.add_child(game)
	game.set_process(false)
	game.audio.muted = true
	game.mouse = Vector2(-1000,-1000)
	var profile := "user://showcase_%d_%d.json" % [OS.get_process_id(),Time.get_ticks_usec()]
	game.save = game.OrchardSave.new(true,profile)
	for stage in ["t1","t2","t3"]:
		game.save.commit(game.save.journal.record_clear(stage,4))
	_start("t4")
	for frame in 63:
		_tick()
	if game.model.slots.count(null) == 5 and game.model.seed_cards[2].cooldown_rem > 0:
		await _capture("01_live_garden_start")

	game.bridge.equip_chime(3)
	for frame in 650:
		_tick()
		var at: Vector2 = game._fruit_center(3)
		game.bridge.click_cut(at.x,at.y)
		if game.model.cores >= 1:
			game.mouse = game._garden_card_rect(1).get_center()
			game._begin_drag(MOUSE_BUTTON_LEFT,false)
			game.mouse = game._fruit_center(0)
			if game.model.card_drag_active and game._merge_preview(0) != null:
				await _capture("02_drag_slowmo_graft")
			game._finish_drag()
			break

	_start("t4")
	game.bridge.plant_seed_card(3,5)
	for frame in 1000:
		_tick()
		if game.model.slot_geometry.any(func(g): return g.is_being_gnawed and g.vine_hp < 73):
			await _capture("03_bee_vine_danger")
			break

	_start("t4")
	for frame in 500:
		_tick()
		if game.model.slots[0] != null and game.model.slots[0].stage == 2:
			var at: Vector2 = game._fruit_center(0)
			game.bridge.slash_cut(at+Vector2(5,5),at,-30)
		if game.model.stage_gold == 30:
			await _capture("04_harvest_basket_gold")
			break
	for frame in 2400:
		_tick()
		if game.model.stage == "Result":
			var restored = game.OrchardSave.new(true,profile)
			if restored.data.gold == game.model.result_gold_earned and restored.data.gold > 0:
				await _capture("05_result_gold_saved")
			break
	DirAccess.remove_absolute(profile)
	game.queue_free()
	await process_frame
	print("Showcase: %d / 5 rendered PNGs" % captured)
	quit(0 if captured==5 else 1)

func _start(stage: String) -> void:
	game.world.scale = Vector2.ONE
	game.elapsed = 0.0
	game.start_stage(stage)
	game.next_button.pressed.emit()
	game.hud.show()

func _tick() -> void:
	game.bridge.advance(STEP)
	game.elapsed += STEP
	game.effects = game.effects.filter(func(e):return e.until>game.elapsed)
	game._refresh_model()
	game._drain_events()

func _capture(stem: String) -> void:
	game.world.queue_redraw()
	await process_frame
	await RenderingServer.frame_post_draw
	var frame := root.get_texture().get_image()
	var path := destination.path_join(stem+".png")
	if frame==null or frame.get_size()!=Vector2i(480,270) or frame.save_png(path)!=OK:
		push_error("Capture failed: "+stem)
		return
	captured+=1
	print(stem," ",frame.get_size()," ",FileAccess.get_size(path)," bytes")
