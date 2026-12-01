extends SceneTree

const GAME = preload("res://scenes/main.tscn")
const STEP := 1.0 / 30.0
var game: Node
var destination := ProjectSettings.globalize_path("res://../target/showcase_v06").simplify_path()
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
	for stage in ["t1","t2","t3"]:
		game.save.commit(game.save.journal.record_clear(stage,4))
	_start("t4")
	game.bridge.equip_plant(2,2)
	game.bridge.drop_seed(3,2)
	game._refresh_model()
	game._drain_events()
	if game.model.hellhound.present and not game.model.lulucy and game.model.slots[2].kind==8:
		await _capture("01_single_master_prep")

	_start("t3")
	game.next_button.pressed.emit()
	for frame in 380:
		_tick()
		var berry: Dictionary = game.model.slots[2]
		if berry.stage==2 or (game.model.cauldron.fill>0 and berry.hanging):
			game.bridge.cut_fruit(2)
		if game.model.cauldron.fill>0 and game.effects.any(func(e):return e.get("brew",-1)==0):
			for i in 5:
				_tick()
			await _capture("02_t3_cauldron")
			break

	_start("t4")
	for slot in [0,1,2,4,5]:
		game.bridge.equip_plant(slot,2)
	game.next_button.pressed.emit()
	var caught := false
	for frame in 1600:
		_tick()
		if game.model.stage=="Result":
			break
		for slot in [0,1,2,4,5]:
			var f = game.model.slots[slot]
			if f != null and f.kind==2 and f.stage>0 and game.model.monsters.any(func(e):return e.kind==4 and e.pos[0]-game.slot_x[slot]>55):
				game.bridge.cut_fruit(slot)
		for m in game.model.monsters:
			if m.kind!=4 or game._ground(m.pos[0])-m.pos[1]<32:
				continue
			for b in game.model.bodies:
				if b.rolling and absf(b.pos[0]-m.pos[0])<14:
					_focus((game._vec(b.pos)+game._vec(m.pos))*0.5,1.7)
					await _capture("03_jump_frog")
					caught = true
					break
			if caught: break
		if caught: break

	_start("t4")
	game.next_button.pressed.emit()
	for frame in 500:
		_tick()
		if game.model.monsters.any(func(m):return m.kind==5 and m.gnawing!=null):
			var bell: Vector2 = game._fruit_center(3)
			if game.bridge.click_cut(bell.x,bell.y):
				for i in 12:
					_tick()
				_focus(Vector2(336,81),1.8)
				await _capture("04_fruit_bee")
				break

	_start("t5")
	game.next_button.pressed.emit()
	for frame in 500:
		_tick()
		if frame<100 and game.model.cards.size()>0:
			var slot := 4 if game.model.slots[4]==null else 2
			if game.model.slots[slot]==null:
				game.bridge.plant_card(int(game.model.cards[0].id),slot)
		if game.model.cards.size()>=5 and game.model.cards.back().age>35 and game.model.monsters.size()>=4:
			await _capture("05_t5_conveyor")
			break
	game.queue_free()
	await process_frame
	print("Showcase: %d / 5 rendered PNGs" % captured)
	quit(0 if captured==5 else 1)

func _start(stage: String) -> void:
	game.world.scale = Vector2.ONE
	game.elapsed = 0.0
	game.start_stage(stage,true)
	game.hud.show()

func _tick() -> void:
	game.bridge.advance(STEP)
	game.elapsed += STEP
	game.effects = game.effects.filter(func(e):return e.until>game.elapsed)
	game._refresh_model()
	game._drain_events()

func _focus(pos: Vector2, zoom: float) -> void:
	game.world.scale = Vector2.ONE*zoom
	game.world.position = Vector2(clampf(240-pos.x*zoom,480*(1-zoom),0),
		clampf(135-pos.y*zoom,270*(1-zoom),0)).round()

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
