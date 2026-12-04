extends SceneTree

const SCENE = preload("res://scenes/main.tscn")
const STEP := 1.0 / 120.0
const SaveStore = preload("res://scripts/orchard_save.gd")
var failures := 0

func _initialize() -> void:
	# Fail if a runtime error interrupts the probe before it can quit.
	create_timer(30.0).timeout.connect(func(): quit(1))
	call_deferred("_run")

func _check(condition: bool, message: String) -> void:
	if not condition:
		failures += 1
		push_error(message)

func _state(bridge: RefCounted) -> Dictionary:
	return JSON.parse_string(bridge.snapshot())

func _events(bridge: RefCounted) -> Array:
	return JSON.parse_string(bridge.take_events())

func _has_event(events: Array, key: String) -> bool:
	return events.any(func(event): return event[0] == key)

func _mouse_button(game: Node, at: Vector2, button: MouseButton, pressed: bool, shift := false) -> void:
	var event := InputEventMouseButton.new()
	event.position = at
	event.button_index = button
	event.pressed = pressed
	event.shift_pressed = shift
	game._unhandled_input(event)

func _drag(game: Node, from: Vector2, to: Vector2, button: MouseButton, shift := false) -> void:
	_mouse_button(game, from, button, true, shift)
	_mouse_button(game, to, button, false, shift)

func _run() -> void:
	_check_disk_save()
	var game := SCENE.instantiate()
	game.persistent = false
	root.add_child(game)
	await process_frame
	game.set_process(false)
	game.audio.muted = true
	_check(game.background.get_size() == Vector2(480, 270), "Pixel pipeline dimensions")
	_check(game.shell.page == "Title" and not game.hud.visible and game.mute_button.is_visible_in_tree(), "Initial Title")
	game.shell.buttons.stages.pressed.emit()
	_check(game.shell.page == "StageSelect" and game.shell.buttons["1-2"].disabled and game.shell.buttons["1-9"].disabled and game.shell.buttons["1-10"].disabled, "Ten-stage roadmap gates")
	game.shell.buttons.test.pressed.emit()
	_check(not game.shell.buttons["1-9"].disabled, "Practice stage selection")
	game.shell.buttons["1-9"].pressed.emit()
	_check(game.practice_run and not game.save.collected(15) and not game.save.data.started, "Practice altered campaign")
	game.home_button.pressed.emit()
	game.shell.buttons.stages.pressed.emit()
	game.shell.buttons.test.pressed.emit()
	game.shell.buttons.other.pressed.emit()
	_check(game.shell.page == "Almanac" and game.save.entries.size() == 17 and game.save.data.fruits.size() == 1, "Default collection")
	game.shell.buttons.other.pressed.emit()
	game.shell.buttons["1-1"].pressed.emit()
	_check(game.model.stage == "Prep" and game.model.level_id == "1-1", "Initial formal Prep")
	_check(game.model.preview == [0.0, 3.0] and game.next_button.text == "开始守卫", "T1 preview and start")
	await _check_green_input(game)
	_check_campaign(game)
	_check_grafts(game)
	await _check_live_cargo(game)
	_check_belt(game)
	_check_defeat(game)
	game._toggle_mute()
	_check(not game.audio.muted, "Audio control")
	game.audio.muted = true
	game.queue_free()
	await create_timer(0.15).timeout
	if failures == 0:
		print("Slope Orchard v0.8.0 probe passed: Title -> StageSelect -> Almanac -> Prep -> Battle, campaign records, practice isolation, Sandbox, 10 recipes, cargo, retries, single master, audio, live cards, shears, chime, slow motion, grafting and gold settlement.")
	quit(0 if failures == 0 else 1)

func _check_disk_save() -> void:
	if OS.has_feature("web"):
		return
	var path := "user://probe_%d_%d.json" % [OS.get_process_id(),Time.get_ticks_usec()]
	var first := SaveStore.new(true,path)
	first.commit(first.journal.begin_campaign())
	first.commit(first.journal.record_clear("1-1",4))
	first.commit(first.journal.discover(10))
	first.commit(first.journal.set_muted(true))
	_check(FileAccess.file_exists(path), "Desktop save missing")
	var restored := SaveStore.new(true,path)
	_check(restored.data == first.data and restored.collected(10) and restored.collected(14)
		and restored.continue_stage() == "1-2" and restored.data.muted, "Desktop save round trip")
	var legacy: String = restored.journal.encode().replace('"gold":0,', "")
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(legacy)
	file.close()
	var upgraded := SaveStore.new(true,path)
	_check(upgraded.data.gold == 0 and upgraded.collected(10), "Legacy profile lost collection")
	var bridge: RefCounted = ClassDB.instantiate("OrchardBridge")
	bridge.start_level("1-2")
	bridge.start_battle()
	for i in 850:
		bridge.advance(0.25)
		var state := _state(bridge)
		if state.stage_gold == 0 and state.slots[0].stage == 2:
			var xy: Array = state.slot_geometry[0].fruit_center
			var center := Vector2(xy[0],xy[1])
			bridge.slash_cut(center+Vector2(5,5),center,-30)
		if state.stage == "Result":
			break
	upgraded.settle(bridge)
	upgraded.settle(bridge)
	_check(SaveStore.new(true,path).data.gold == 15,"Giant harvest, defeat payout and duplicate claim on disk")
	DirAccess.remove_absolute(path)

func _scene_pixel(frame: Image, at: Vector2i) -> Color:
	return frame.get_pixelv(at * frame.get_size() / Vector2i(480, 270))

func _check_green_input(game: Node) -> void:
	var bridge: RefCounted = game.bridge
	_check(not bridge.start_level("unknown"), "Unknown level accepted")
	_check(not bridge.cut_fruit(-1) and not bridge.cut_fruit(1), "Invalid cuts accepted")
	_check(bridge.swap_plants(2, 1), "Could not set up neighboring vines")
	game.next_button.pressed.emit()
	bridge.advance(0.25)
	bridge.advance(0.25)
	bridge.advance(11 * STEP)
	_check(not bridge.cut_fruit(0), "Fruit was cut before the green threshold")
	bridge.advance(STEP)
	game._refresh_model()
	var first: Vector2 = game._fruit_center(0)
	var slot: Dictionary = game.model.slots[0]
	_check(slot.stage == 0 and slot.hanging and slot.growth >= 0.15, "T1 apple did not hang at green threshold")
	_check(game.model.slot_geometry[0].cut_radius >= 22.0, "Green hitbox is smaller than 22 px")
	var outside := first + Vector2(0, 22.5)
	_check(not bridge.click_cut(outside.x, outside.y), "Green cut accepted outside its radius")
	var at := first + Vector2(0, 21)
	_drag(game, at, at, MOUSE_BUTTON_LEFT)
	_check(game.model.bodies.size() == 1 and not game.model.slots[0].hanging, "Green mouse click at 21 px missed")
	if game.model.bodies.size() != 1:
		return
	_check(game._vec(game.model.bodies[0].pos).is_equal_approx(game._drop_guide(0)),
		"Click drop did not begin on the guide")
	_check(game.effects.size() == 1, "Green click did not dispatch cut effects")
	_check(absf(game.model.slot_geometry[1].sway_angular_vel) > 0.01, "Green cut did not impart a neighbor impulse")
	bridge.advance(0.25)
	game._refresh_model()
	var geometry: Dictionary = game.model.slot_geometry[1]
	var center: Vector2 = game._fruit_center(1)
	var hook: Vector2 = game._vec(geometry.hook)
	var angle: float = geometry.sway_angle
	_check(absf(rad_to_deg(angle)) >= 8.0 and absf(rad_to_deg(angle)) <= 18.01, "Neighbor cut did not visibly swing the vine")
	_check(center.distance_to(hook + Vector2.DOWN.rotated(-angle) * 18.0) < 0.005,
		"Sway geometry disagrees with core pendulum")
	var guide: Vector2 = game._drop_guide(1)
	_check(is_equal_approx(guide.x, game.model.slot_x[1]) and is_equal_approx(guide.y, game.model.trellis_y)
		and absf(center.x - guide.x) > 2.0, "Guide followed the visual sway")
	_check(is_equal_approx(game.model.bodies[0].pos[0], game.model.slot_x[0])
		and is_zero_approx(game.model.bodies[0].velocity[0]), "Click drop drifted horizontally")
	game.mouse = center + Vector2(0, 21)
	_check(game._focused_fruit() == 1, "Drop guide did not focus the swayed green fruit")
	game.world.queue_redraw()
	await process_frame
	if DisplayServer.get_name() != "headless":
		await RenderingServer.frame_post_draw
		var frame := root.get_texture().get_image()
		var y := roundi(guide.y) + 42
		_check(_scene_pixel(frame, Vector2i(roundi(guide.x), y)).r > _scene_pixel(frame, Vector2i(roundi(center.x), y)).r,
			"Rendered drop guide did not stay on the launch column")
	var from := center + Vector2(-24, 21)
	_mouse_button(game, from, MOUSE_BUTTON_LEFT, true)
	var motion := InputEventMouseMotion.new()
	motion.position = center + Vector2(24, 21)
	motion.relative = motion.position - from
	motion.velocity = Vector2(900, 0)
	game._unhandled_input(motion)
	_mouse_button(game, motion.position, MOUSE_BUTTON_LEFT, false)
	_check(game.model.bodies.size() == 2 and game.model.bodies.back().stage == 0 and game.trail_angled
		and game._vec(game.model.bodies.back().pos).is_equal_approx(guide)
		and game.model.bodies.back().velocity[0] > 0.0,
		"Green slash at 21 px missed")
	for i in 4:
		bridge.advance(0.25)
	var events := _events(bridge)
	_check(_has_event(events, "green_splat"), "Green apple did not emit green_splat")
	for event in events:
		game._effect(event)
	await process_frame
	game._restart("1-1")
	game.next_button.pressed.emit()
	for i in 3:
		bridge.advance(0.25)
	_check(bridge.cut_fruit_angled(0, -29.2), "Could not slash a green apple toward the protagonist")
	for i in 3:
		bridge.advance(0.25)
	game._refresh_model()
	game._drain_events()
	_check(game.chief_bonk_until > game.elapsed and game.model.protagonist.hp == 5,
		"Green bonk did not show stars or altered the protagonist's health")
	await process_frame

func _t1_cuts(bridge: RefCounted, state: Dictionary) -> void:
	for i in state.slots.size():
		var fruit = state.slots[i]
		if fruit == null or fruit.stage == 0:
			continue
		for enemy in state.monsters:
			var speed := 16.0 if enemy.kind == 3 else 29.0
			var fall := sqrt(2.0 * maxf(0.0, enemy.pos[1] - state.trellis_y - 6.0) / 610.0)
			var relative_x: float = enemy.pos[0] - state.slot_x[i] - speed * fall
			if absf(relative_x) <= 4.5:
				bridge.cut_fruit(i)
				break

func _check_campaign(game: Node) -> void:
	game._restart("1-1")
	game.next_button.pressed.emit()
	var bridge: RefCounted = game.bridge

	var saw_warning := false
	for level in ["1-1", "1-2","1-3"]:
		if level != "1-1":
			_check(game.model.stage == "Prep" and game.companion_button.visible, "T2 companion selection")
			game.next_button.pressed.emit()
		var state: Dictionary
		for frame in 3400:
			state = _state(bridge)
			if state.huge_wave_banner_ticks > 0 and not saw_warning:
				game.audio.muted = false
				var voice: int = game.audio.voice
				game._refresh_model()
				saw_warning = game.huge_wave_label.visible and game.huge_wave_label.text == "一大波怪物正在靠近！"
				_check(game.audio.players[voice].stream == game.audio.sounds.huge_wave, "Final-wave warning sound")
				var next_voice: int = game.audio.voice
				game._refresh_model()
				_check(game.audio.voice == next_voice, "Final-wave warning sound repeated")
				game.audio.muted = true
			if state.stage == "Result":
				break
			if level == "1-1":
				_t1_cuts(bridge, state)
			else:
				for spec in [[2,1],[4,2],[1,1],[5,0],[3,1]]:
					if state.slots[spec[0]] == null:
						bridge.plant_seed_card(spec[1],spec[0])
				for i in state.slots.size():
					var item = state.slots[i]
					if item != null and item.stage >= 1:
						bridge.cut_fruit(i)
				for body in state.bodies:
					if body.stage > 0 and state.monsters.any(func(m): return m.pos[0] > body.pos[0] and m.pos[0]-body.pos[0]<160):
						bridge.trigger_home_run(body.pos[0],body.pos[1])
			bridge.advance(0.10)
			bridge.take_events()
		game._refresh_model()
		_check(not game.huge_wave_label.visible, "Final-wave warning persisted into the result")
		_check(game.model.phase == game.VICTORY, "Campaign victory in " + level)
		_check(game.save.data.clears.get(level,0) == game.model.protagonist.hp, "Best hearts in " + level)
		game.next_button.pressed.emit()
	_check(saw_warning, "Final-wave warning reached the HUD")
	_check(game.model.level_id == "1-4" and not game.model.grafting, "T2 to T3 cauldron")
	game.next_button.pressed.emit()
	bridge.plant_seed_card(3,2)
	for frame in 650:
		bridge.advance(0.2)
		var state := _state(bridge)
		if state.phase == game.VICTORY:
			break
		for spec in [[4,2],[1,1],[5,0],[3,1]]:
			if state.slots[spec[0]] == null:
				bridge.plant_seed_card(spec[1],spec[0])
		for i in [0,1,3,4,5]:
			var fruit = state.slots[i]
			if fruit != null and fruit.stage > 0:
				bridge.cut_fruit(i)
		if state.slots[2].stage == 2:
			bridge.cut_fruit(2)
	game._refresh_model()
	_check(game.model.cauldron.fill == 100 and game.save.collected(15) and game.save.collected(3), "Cauldron unlocks")
	game.next_button.pressed.emit()
	_check(game.model.level_id == "1-5" and game.model.conveyor,"Bowling unlocked")

func _check_grafts(game: Node) -> void:
	var recipes := [[0,0,4],[1,1,5],[2,2,6],[3,3,7],[2,3,8],[0,2,9],[1,2,10],[1,3,11],[0,1,12],[0,3,13]]
	var mode := "sandbox"
	game._restart(mode)
	for recipe in recipes:
		var expected: int = recipe[2]
		for reverse in [false,true]:
			var a: int = recipe[int(reverse)]
			var b: int = recipe[1-int(reverse)]
			var button := MOUSE_BUTTON_RIGHT if mode == "sandbox" else MOUSE_BUTTON_LEFT
			game.bridge.equip_plant(0,a)
			game.bridge.equip_plant(1,b)
			game._refresh_model()
			var target: Vector2 = game._fruit_center(1)
			var seed: Vector2 = game.SEEDS + Vector2(a*game.SEED_STEP,0)
			_mouse_button(game, seed if reverse else game._fruit_center(0), MOUSE_BUTTON_LEFT if reverse else button, true)
			game.mouse = target
			var hover = game._merge_preview(1)
			_check(hover != null and hover.kind == expected and not hover.name.is_empty(), "Missing preview in "+mode)
			_check(game.model.slots[1].kind == b, "Hover mutated the rack")
			_mouse_button(game,target,MOUSE_BUTTON_LEFT if reverse else button,false)
			var result: Dictionary = game.model.slots[1]
			_check(result.kind == expected and hover != null and result.name == hover.name, "Preview/commit mismatch in "+mode)
			_check(game.save.collected(expected), "Committed recipe missing from Almanac")
			_check(game.effects.any(func(e): return e.has("merge_slot") and e.merge_slot == 1), "Missing synthesis feedback")
			_drag(game, seed, target, MOUSE_BUTTON_LEFT)
			_check(game.model.slots[1].kind == expected, "Third seed overwrote a hybrid")
			_drag(game, target,target,MOUSE_BUTTON_RIGHT)
			_check(int(game.model.slots[1].kind) in [a,b], "Right-click split failed")
			_drag(game, target,seed,button)
			_check(game.model.slots[1] == null, "Return to seed tray failed")
	game._restart("1-9")
	_check(game.model.slots.count(null)==5 and not game.bridge.equip_plant(1,2),"T4 prep is master-only")
	game.lulucy_button.pressed.emit()
	_check(game.model.lulucy and not game.model.hellhound.present,"Exclusive master")
	game.next_button.pressed.emit()
	var at: Vector2 = game._garden_card_rect(0).get_center()
	var target: Vector2 = game._fruit_center(5)
	_mouse_button(game,at,MOUSE_BUTTON_LEFT,true)
	_check(game.model.card_drag_active and not game.swiping,"Garden drag owns gesture")
	_mouse_button(game,target,MOUSE_BUTTON_LEFT,false)
	_check(not game.model.card_drag_active and game.model.slots[5].kind==0 and not game.model.seed_cards[0].ready,"Live planting")
	_drag(game,game.SHEARS_RECT.get_center(),target,MOUSE_BUTTON_LEFT)
	_check(game.model.slots[5]==null and game.model.shears_cooldown>0,"Live shears")
	_drag(game,game.CHIME_RECT.get_center(),target,MOUSE_BUTTON_LEFT)
	_check(game.model.slots[5].type=="chime","Reserve chime")
	for frame in 80:
		var bell: Vector2 = game._fruit_center(5)
		game.bridge.click_cut(bell.x,bell.y)
		game.bridge.advance(0.25)
		game._refresh_model()
		if game.model.cores >= 1:
			break
	_mouse_button(game,game._garden_card_rect(1).get_center(),MOUSE_BUTTON_LEFT,true)
	var recipe = game._merge_preview(0)
	_check(recipe != null and recipe.kind==12,"Charged live preview")
	_mouse_button(game,game._fruit_center(0),MOUSE_BUTTON_LEFT,false)
	_check(game.model.slots[0].kind==12 and game.model.cores==0,"Graft consumes one core")
	var records: Dictionary = game.save.data.clears.duplicate()
	game.start_stage("1-9",true)
	game.lulucy_button.pressed.emit()
	game.next_button.pressed.emit()
	var tiers := {}
	var oil := false
	var burst := false
	for i in 2400:
		var state := _state(game.bridge)
		if state.stage == "Result":
			break
		for spec in [[2,3],[4,2],[1,1],[5,0],[3,1]]:
			if state.slots[spec[0]] == null:
				game.bridge.plant_seed_card(spec[1],spec[0])
		for slot in state.slots.size():
			var fruit = state.slots[slot]
			if fruit != null and fruit.type == "fruit" and fruit.stage > 0 and state.monsters.any(func(m): return absf(m.pos[0] - state.slot_x[slot] - 10) < 24):
				game.bridge.cut_fruit(slot)
		game.bridge.advance(0.1)
		var events := _events(game.bridge)
		oil = oil or _has_event(events, "oil")
		burst = burst or _has_event(events, "fragile")
		for body in state.bodies:
			if body.kind == 1:
				tiers["spent" if body.near_shatter else ("fresh" if body.energy_ratio == 1.0 else "cracked")] = true
	game._refresh_model()
	_check(game.model.stage == "Result", "Mixed wave practice finished")
	_check(game.save.data.clears == records, "Practice victory modified the campaign")
	_check(oil and burst and tiers.size() == 3, "T4 oil burst and all three melon snapshot tiers")
	game._restart("sandbox")
	game.companion_button.pressed.emit()
	_check(not game.model.lulucy and not game.model.hellhound.present, "Sandbox empty master slot")
func _check_live_cargo(game: Node) -> void:
	for recipe in [[2,3,8],[1,3,11]]:
		game._restart("sandbox")
		for slot in [0,1,2,4,5]:
			game.bridge.remove_plant(slot)
		game.bridge.equip_plant(4,recipe[0])
		game.bridge.drop_seed(recipe[1],4)
		var carried := false
		for frame in 400:
			game.bridge.advance(0.1)
			var state := _state(game.bridge)
			if state.slots[4].stage >= 1:
				game.bridge.cut_fruit(4)
			for body in state.bodies:
				if body.kind != recipe[2] or body.passengers.is_empty():
					continue
				var passenger: Dictionary = body.passengers[0]
				_check(passenger.has("kind") and not state.monsters.any(func(m): return m.id == passenger.id),
					"Carried monster must appear once in the snapshot")
				_check(body.radius > 0 and (body.kind != 8 or body.rotation > 0), "Missing carrier geometry")
				carried = true
				break
			if carried:
				game._refresh_model()
				await process_frame
				break
		_check(carried, "Missing live passenger for recipe %d" % recipe[2])

func _check_belt(game: Node) -> void:
	game.start_stage("1-10",true)
	_check(game.model.conveyor and not game.model.can_configure and not game.bridge.equip_plant(1,0),"Conveyor has master-only setup")
	game.lulucy_button.pressed.emit()
	game.next_button.pressed.emit()
	for i in 8:
		game.bridge.advance(0.25)
	game._refresh_model()
	var card: Dictionary = game.model.cards[0]
	var count: int = game.model.cards.size()
	var at: Vector2 = game._card_rect(0,card.age).get_center()
	_drag(game,at,Vector2(50,150),MOUSE_BUTTON_LEFT)
	_check(game.model.cards.size()==count,"Invalid belt drop consumed card")
	_drag(game,at,game._fruit_center(2),MOUSE_BUTTON_LEFT)
	_check(game.model.slots[2].kind==card.kind and game.model.cards.size()==count-1,"Belt card planting")
	_mouse_button(game,game._fruit_center(2),MOUSE_BUTTON_LEFT,true)
	_check(game.swiping and game.dragged_item<0,"Battle vine started planting drag")
	_mouse_button(game,game._fruit_center(2),MOUSE_BUTTON_LEFT,false)

func _check_defeat(game: Node) -> void:
	game._restart("1-2")
	game.companion_button.pressed.emit()
	game.next_button.pressed.emit()
	for direct in [true, false]:
		for i in 1400:
			game.bridge.advance(0.25)
			var state := _state(game.bridge)
			if state.phase == game.REINFORCEMENT:
				game.bridge.equip_plant(state.slots.find(null), 1)
			if state.stage == "Result":
				break
		game._refresh_model()
		_check(game.model.phase == game.DEFEAT and game.retry_button.visible, "Defeat controls")
		if direct:
			game.next_button.pressed.emit()
		else:
			game.retry_button.pressed.emit()
		_check(game.model.stage == ("Battle" if direct else "Prep") and game.model.slots[0].kind == 0
			and game.model.protagonist.hp == 5 and game.model.hellhound.present, "Retry restores chosen setup")
