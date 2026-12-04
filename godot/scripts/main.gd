extends Node2D

const Art = preload("res://scripts/art.gd")
const RetroAudio = preload("res://scripts/retro_audio.gd")
const Shell = preload("res://scripts/shell.gd")
const OrchardSave = preload("res://scripts/orchard_save.gd")
const HUGE_WAVE_BANNER := Rect2(117, 37, 246, 33)
const FONT = preload("res://assets/SlopeOrchardSansSC.ttf")
const CLOUDS := [
	Vector3i(14, 70, 31), Vector3i(88, 35, 45), Vector3i(174, 79, 37),
	Vector3i(262, 31, 42), Vector3i(346, 90, 50), Vector3i(415, 54, 48),
]
const RESERVE := Vector2(182, 205)
const RESERVE_STEP := 21
const INK := Color("#202b3e")
const PAPER := Color("#fff4d9")
const GOLD := Color("#ffcd72")
const PINK := Color("#ff82b7")
const FRUIT_COLORS := [Color("#f4504f"), Color("#a2d45d"), Color("#ffad47"), Color("#bc6cc9"),
	Color("#ec5464"), GOLD, Color("#576078"), Color("#bf68cf"), Color("#98da66"), Color("#ff7267"),
	Color("#f3ad4d"), Color("#d995e8"), Color("#b5de74"), Color("#ed81bd")]
const GREEN := Color("#c6eb82")
const SLASH := Color("#ffd27e")
const WAVE := 0
const REINFORCEMENT := 1
const PREP := 5
const SEEDS := Vector2(44, 235)
const SEED_STEP := 24
const CARD_DRAG := 10000
const SEED_DRAG := 1000
const VICTORY := 2
const DEFEAT := 3
const SANDBOX := 4
const DASH_VFX_TIME := 0.23
const COMBO_HITSTOP := 0.020

var bridge: RefCounted
var model: Dictionary
var slot_x: Array
var background: Texture2D
var horizons: Array[Texture2D] = []
var canopy: Texture2D
var clouds: Array[ImageTexture] = []
var fruit_textures: Array[ImageTexture] = []
var green_fruits: Array[ImageTexture] = []
var fruit_flashes: Array[ImageTexture] = []
const KATAMARI := 8
const BUBBLE := 11
const PINBALL := 12
const CANDY := 13
var basket_sprite: Texture2D
var pot: Texture2D
var marble: Texture2D
var monsters: Array[ImageTexture] = []
var monster_flashes: Array[ImageTexture] = []
var shield_lids: Array[ImageTexture] = []
var hound_frames := {}
var bell: ImageTexture
var chief: ImageTexture
var chief_flash: ImageTexture
var hearts: Array[ImageTexture] = []
var pink_heart: ImageTexture
var sweat: ImageTexture
var audio: Node
var world: Node2D
var hud: Control
var wave_label: Label
var sandbox_result: Button
var huge_wave_label: Label
var hint: Label
var next_button: Button
var mute_button: Button
var lulucy_sprite: ImageTexture
var lulucy_button: Button
var retry_button: Button
var drag_swap := false
var staff_until := 0.0
var companion_button: Button
var home_button: Button
var shell: Shell
var save: OrchardSave
var persistent := true
var practice_run := false
var demo_time := 0.0
var demo_slot := 0
var elapsed := 0.0
var hitstop := 0.0
var shake := 0.0
var mouse := Vector2(-100, -100)
var trail: Array[Vector2] = []
var trail_life := 0.0
var trail_angled := false
var swiping := false
var swipe_moved := false
var press_at := Vector2.ZERO
var dragged_item := -1
const SHEARS := 900
const CHIME := 901
const SHEARS_RECT := Rect2(420, 231, 54, 34)
const CHIME_RECT := Rect2(260, 231, 43, 34)
const SEED_NAMES := ["红苹果", "弹跳甜瓜", "保龄南瓜", "粘液莓"]
var next_gnaw_sound := 0.0
var drag_button := 0
var drag_item: Dictionary = {}
var flashes := {}
var effects: Array[Dictionary] = []
var dash: Dictionary = {}
var current_phase := -1
var hound_charge_until := 0.0
var wild_reaction := {}
var chief_bonk_until := 0.0

func _ready() -> void:
	bridge = ClassDB.instantiate("OrchardBridge")
	var layout: Dictionary = JSON.parse_string(bridge.snapshot())
	slot_x = layout.slot_x
	background = Art.scenery(slot_x)
	horizons.assign([Art.horizon(false), Art.horizon(true)])
	canopy = Art.canopy()
	for cloud in CLOUDS:
		clouds.append(Art.cloud(cloud.z))
	for i in Art.FRUIT.size():
		fruit_textures.append(Art.sprite(Art.FRUIT[i], Art.FRUIT_PALETTES[i]))
		green_fruits.append(Art.sprite(Art.FRUIT[i], Art.GREEN_FRUIT_PALETTE))
		fruit_flashes.append(Art.sprite(Art.FRUIT[i], Art.FRUIT_PALETTES[i], true))
	for mask in Art.HYBRIDS:
		var sprite := Art.sprite(mask, Art.HYBRID_PALETTE)
		fruit_textures.append(sprite)
		green_fruits.append(sprite)
		fruit_flashes.append(Art.sprite(mask, Art.HYBRID_PALETTE, true))
	marble = Art.sprite(Art.MARBLE, Art.HYBRID_PALETTE)
	var slime_colors := {"O": "#23483c", "L": "#68c35c", "D": "#388e52", "H": "#c6ed85", "W": "#ffffdc"}
	var boar_colors := {"O": "#302d39", "G": "#8497a0", "B": "#506778", "H": "#c9dade",
		"W": "#fff1c7", "P": "#a47159", "R": "#bb8567", "D": "#74504b"}
	monsters.assign([Art.sprite(Art.SLIME, slime_colors), Art.sprite(Art.BOAR, boar_colors),
		Art.sprite(Art.SHIELD, Art.SHIELD_PALETTE)])
	monster_flashes.assign([Art.sprite(Art.SLIME, slime_colors, true), Art.sprite(Art.BOAR, boar_colors, true),
		Art.sprite(Art.SHIELD, Art.SHIELD_PALETTE, true)])
	for spec in [[Art.FROG, Art.FROG_COLORS], [Art.BEE, Art.BEE_COLORS]]:
		if monsters.size() == 3:
			monsters.append(Art.hellhound("patrol",0))
			monster_flashes.append(monsters[3])
		monsters.append(Art.sprite(spec[0],spec[1]))
		monster_flashes.append(Art.sprite(spec[0],spec[1],true))
	monsters.append(monsters[1])
	monster_flashes.append(monster_flashes[1])
	basket_sprite = Art.sprite(Art.BASKET, Art.BASKET_COLORS)
	pot = Art.sprite(Art.CAULDRON,Art.POT_COLORS)
	for lid in Art.POT_LIDS:
		shield_lids.append(Art.sprite(lid, Art.LID_PALETTE))
	for pose in ["patrol", "charge", "tamed", "nap", "pant", "munch", "dizzy", "sour"]:
		hound_frames[pose] = [Art.hellhound(pose, 0), Art.hellhound(pose, 1)]
	bell = Art.sprite(Art.BELL, {"O": "#624238", "G": "#ffd86c", "P": "#f2af53", "D": "#ca7e43", "H": "#fff1ac"})
	lulucy_sprite = Art.sprite(Art.LULUCY, Art.ALCHEMIST_PALETTE)
	chief = Art.sprite(Art.CHIEF, Art.CHIEF_PALETTE)
	chief_flash = Art.sprite(Art.CHIEF, Art.CHIEF_PALETTE, true)
	hearts.assign([
		Art.sprite(Art.HEART, {"O": "#612e40", "R": "#ff625a", "H": "#ffb17a"}),
		Art.sprite(Art.HEART, {"O": "#141e30", "R": "#41516a", "H": "#50617a"}),
	])
	pink_heart = Art.sprite(Art.HEART, {"O": "#692f55", "R": "#ff82b7", "H": "#ffe0ed"})
	sweat = Art.sprite(Art.SWEAT, Art.SWEAT_PALETTE)
	world = Node2D.new()
	world.draw.connect(_paint_world)
	add_child(world)
	audio = RetroAudio.new()
	add_child(audio)
	save = OrchardSave.new(persistent)
	audio.muted = save.data.muted
	_build_hud()
	shell = Shell.new()
	shell.game = self
	shell.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(shell)
	shell.size = Vector2(480,270)
	mute_button = _button(Vector2(423, 3), Vector2(49, 20), "开声音" if audio.muted else "静音", _toggle_mute, false, self)
	_home()

func _build_hud() -> void:
	hud = Control.new()
	hud.mouse_filter = Control.MOUSE_FILTER_IGNORE
	hud.draw.connect(_paint_hud)
	add_child(hud)
	wave_label = _label(Vector2(87, 5), 11, "")
	hint = _label(Vector2(12, 246), 11, "")
	home_button = _button(Vector2(365, 3), Vector2(53, 20), "主页", _home)
	companion_button = _button(Vector2(175, 226), Vector2(77, 20), "", _toggle_companion)
	lulucy_button = _button(Vector2(256, 226), Vector2(86, 20), "", _toggle_lulucy)
	retry_button = _button(Vector2(297, 234), Vector2(80, 24), "战前整备", func(): _retry(false))
	next_button = _button(Vector2(386, 226), Vector2(85, 22), "开始守卫", _continue_run, true)
	sandbox_result = _button(Vector2(291,226),Vector2(84,22),"满配沙盒",start_stage.bind("sandbox"))
	sandbox_result.hide()
	huge_wave_label = _label(HUGE_WAVE_BANNER.position, 17, "一大波怪物正在靠近！")
	huge_wave_label.size = HUGE_WAVE_BANNER.size
	huge_wave_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	huge_wave_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	huge_wave_label.add_theme_color_override("font_color", Color("#fff1cd"))
	huge_wave_label.hide()

func _label(at: Vector2, size: int, words: String) -> Label:
	var label := Label.new()
	label.position = at
	label.text = words
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.add_theme_font_override("font", FONT)
	label.add_theme_font_size_override("font_size", size)
	label.add_theme_color_override("font_color", PAPER)
	hud.add_child(label)
	return label

func _button(at: Vector2, extent: Vector2, words: String, action: Callable, accent := false, parent: Node = null) -> Button:
	var button := Button.new()
	button.text = words
	button.position = at
	button.focus_mode = Control.FOCUS_NONE
	button.add_theme_font_override("font", FONT)
	button.add_theme_font_size_override("font_size", 11)
	for state in ["normal", "hover", "pressed", "hover_pressed"]:
		var style := StyleBoxFlat.new()
		style.set_border_width_all(1)
		style.border_color = Color("#d89a5d") if accent else Color("#627b8a")
		if state == "normal":
			style.bg_color = Color("#e8ad69") if accent else Color("#303f54")
		else:
			style.bg_color = Color("#ffdc92") if accent else Color("#496176")
		button.add_theme_stylebox_override(state, style)
	for state in ["font_color", "font_hover_color", "font_pressed_color"]:
		button.add_theme_color_override(state, INK if accent else PAPER)
	var disabled_style := StyleBoxFlat.new()
	disabled_style.bg_color = Color("#d6d2b7")
	button.add_theme_stylebox_override("disabled", disabled_style)
	button.add_theme_color_override("font_disabled_color", Color("#4a5a53"))
	button.pressed.connect(action)
	(parent if parent else hud).add_child(button)
	button.size = extent
	return button

func _toggle_mute() -> void:
	audio.muted = not audio.muted
	save.commit(save.journal.set_muted(audio.muted))
	mute_button.text = "开声音" if audio.muted else "静音"

func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT and dragged_item >= 0:
		_stop_drag()
		swiping = false

func _input(event: InputEvent) -> void:
	if dragged_item >= 0 and event is InputEventMouseButton and not event.pressed and event.button_index == drag_button:
		mouse = event.position
		_finish_drag()
		get_viewport().set_input_as_handled()
		return
	if dragged_item >= 0 and event.is_action_pressed("ui_cancel"):
		_stop_drag()
		get_viewport().set_input_as_handled()
		return
	if event.is_pressed() and (event is InputEventMouseButton or event is InputEventKey or event is InputEventScreenTouch):
		audio.unlock()

func _home() -> void:
	hud.hide()
	practice_run = false
	shell.open("Title")
	bridge.start_sandbox()
	bridge.advance(0.25)
	demo_time = 0.0
	demo_slot = 0
	_reset_presentation()

func start_stage(id: String, practice := false) -> void:
	if id != "sandbox" and not practice and not save.journal.stage_open(id):
		return
	practice_run = practice
	shell.open("Game")
	hud.show()
	if id != "sandbox" and not practice:
		save.commit(save.journal.begin_campaign())
	_restart(id)

func _toggle_companion() -> void:
	if bridge.set_hellhound(model.phase != SANDBOX or not model.hellhound.present):
		hound_charge_until = 0
		_refresh_model()

func _toggle_lulucy() -> void:
	if bridge.set_lulucy(model.phase != SANDBOX or not model.lulucy):
		_refresh_model()

func _retry(direct: bool) -> void:
	if bridge.retry(direct):
		_reset_presentation()

func _restart(level_id := "") -> void:
	if level_id.is_empty():
		bridge.reset_run()
	else:
		bridge.start_campaign_level(level_id, save.data.clears.has("1-4") or practice_run or save.collected(15))
	_reset_presentation()

func _reset_presentation() -> void:
	huge_wave_label.hide()
	staff_until = 0
	hitstop = 0
	shake = 0
	hound_charge_until = 0
	wild_reaction.clear()
	chief_bonk_until = 0
	world.position = Vector2.ZERO
	effects.clear()
	dash.clear()
	flashes.clear()
	trail.clear()
	for child in world.get_children():
		child.queue_free()
	_stop_drag()
	swiping = false
	_refresh_model()

func _continue_run() -> void:
	match int(model.phase):
		PREP:
			bridge.start_battle()
			_stop_drag()
			_refresh_model()
		VICTORY:
			if bridge.next_level():
				_reset_presentation()
			else:
				_home()
				shell.open("StageSelect")
		DEFEAT:
			_retry(true)

func _refresh_model() -> void:
	model = JSON.parse_string(bridge.snapshot())
	var phase := int(model.phase)
	if phase in [VICTORY, DEFEAT] and dragged_item >= 0:
		_stop_drag()
	model.phase = phase
	if shell.page != "Game":
		audio.score("pastoral")
		world.queue_redraw()
		return
	if not practice_run and model.level_id != "sandbox":
		if phase in [VICTORY, DEFEAT] and current_phase != phase:
			save.settle(bridge,model.level_id,int(model.protagonist.hp) if phase == VICTORY else 0)
	audio.score("victory" if phase == VICTORY else ("dusk" if phase == DEFEAT else (("harvest" if model.level_id == "1-10" else "battle") if phase in [WAVE, REINFORCEMENT] else "pastoral")))
	sandbox_result.visible = phase == VICTORY and model.level_id == "1-10"
	if not practice_run and model.level_id == "1-10" and not save.collected(16) and model.monsters.any(func(m): return m.kind == 6):
		save.commit(save.journal.discover(16))
	current_phase = phase
	wave_label.text = "满配沙盒" if phase == SANDBOX else ("%s · %s %d/%d" % [
		str(model.level_id).to_upper(), model.level_name, model.wave, model.wave_count])
	var warning_active: bool = model.huge_wave_banner_ticks > 0
	if warning_active and not huge_wave_label.visible:
		audio.play("huge_wave")
	huge_wave_label.visible = warning_active
	companion_button.visible = model.can_select_master and model.companion_slots == 1
	lulucy_button.visible = model.can_select_master and model.can_deploy_lulucy
	companion_button.text = "小黑 · " + ("上阵" if model.hellhound.present else "休息")
	lulucy_button.text = "露露西 · " + ("上阵" if model.lulucy else "休息")
	retry_button.visible = phase == DEFEAT
	next_button.visible = phase in [PREP, DEFEAT, VICTORY]
	hint.position = Vector2(10, 249)
	match phase:
		PREP, SANDBOX:
			next_button.text = "开始守卫"
			var used: int = model.slots.filter(func(item): return item != null).size()
			hint.text = "果架 %d/%d · 拖种子" % [used, model.plant_limit]
			if not model.can_configure:
				hint.text = {"1-2":"拖种子到空架 · 向左斜切收果","1-4":"在锅上方种果 · 切果入锅","1-9":"风铃驱蜂 · 灵感满格后可嫁接"}.get(model.level_id, "")
			if model.conveyor:
				hint.text = "选择伙伴 · 开战后拖卡种植"
			elif phase == SANDBOX:
				hint.text += " · 右拖嫁接 · 右击拆分 · 左键切果"
			elif model.can_configure and model.grafting:
				hint.text += " · 拖到植株嫁接 · 右击拆分 · Shift 换位"
			elif model.can_configure:
				hint.text += " · 拖动植株换位"
		REINFORCEMENT:
			hint.text = "增援到达 · 拖一枚种子到发光空位，继续守卫"
		VICTORY:
			next_button.text = "下一关" if model.next_level != null else "关卡选择"
			hint.text = "测试全解锁 · 练习完成" if practice_run else {"1-1": "小黑加入果园", "1-2": "重甲碾压已开放", "1-4": "露露西加入 · 嫁接已开放", "1-9": "春日丰收夜已开放"}.get(model.level_id,"果园守住了")
		DEFEAT:
			next_button.text = "直接重试"
			hint.text = "果园失守"
		_:
			hint.text = "切果入锅 · 右键加分" if model.cauldron != null else "左键切果 · 右键 Home Run"
			if model.conveyor or model.shears_enabled:
				hint.text = ""
	hud.queue_redraw()
	world.queue_redraw()

func _process(delta: float) -> void:
	elapsed += delta
	if shell.page != "Game":
		if shell.page == "Title":
			demo_time += delta
			if demo_time >= 1.65:
				demo_time -= 1.65
				bridge.cut_fruit([2,4,1,5,0][demo_slot % 5])
				demo_slot += 1
			bridge.advance(delta)
			bridge.take_events()
			_refresh_model()
		return
	mouse = get_global_mouse_position()
	if model.phase in [WAVE,SANDBOX] and elapsed >= next_gnaw_sound and model.slot_geometry.any(func(g): return g.is_being_gnawed):
		audio.play("gnaw")
		next_gnaw_sound = elapsed + 0.23
	if not Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
		swiping = false
	if dragged_item >= 0:
		if not Input.is_mouse_button_pressed(drag_button):
			_stop_drag()
	trail_life = maxf(0.0, trail_life - delta)
	if trail_life == 0.0:
		trail.clear()
	shake = maxf(0.0, shake - delta * 17.0)
	world.position = Vector2(round(sin(elapsed * 137.0) * shake), round(cos(elapsed * 171.0) * shake * 0.55))
	for id in flashes.keys():
		if flashes[id] < elapsed:
			flashes.erase(id)
	effects = effects.filter(func(effect: Dictionary): return effect.until > elapsed)
	var frozen := minf(hitstop, delta)
	hitstop -= frozen
	bridge.advance(delta - frozen)
	_refresh_model()
	_drain_events()

func _drain_events() -> void:
	var events: Array = JSON.parse_string(bridge.take_events())
	for i in events.size():
		var combo_hit := false
		if events[i][0] == "hit":
			# Core emits hit, optional die, then bounce and combo.
			var next := i + 1
			if next < events.size() and events[next][0] == "die":
				next += 1
			combo_hit = next + 1 < events.size() and events[next][0] == "bounce" \
				and events[next + 1][0] == "combo_bounces" and events[next + 1][3]
		_effect(events[i], combo_hit)

func _unhandled_input(event: InputEvent) -> void:
	if shell.page != "Game":
		return
	if event is InputEventMouseButton and event.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT]:
		mouse = event.position
		if event.pressed:
			if dragged_item >= 0:
				return
			if event.button_index == MOUSE_BUTTON_RIGHT and not event.shift_pressed and (model.phase != SANDBOX or _slot_near(mouse, 19) < 0):
				var target := mouse - world.position
				if bridge.trigger_home_run(target.x, target.y):
					_refresh_model()
					_drain_events()
					return
			if _begin_drag(event.button_index, event.shift_pressed):
				return
			if event.button_index == MOUSE_BUTTON_LEFT and model.phase in [WAVE, SANDBOX]:
				swiping = true
				swipe_moved = false
				press_at = mouse
				trail.clear()
		else:
			if event.button_index == drag_button:
				_finish_drag()
			if swiping and event.button_index == MOUSE_BUTTON_LEFT:
				if not swipe_moved:
					var target := mouse - world.position
					bridge.click_cut(target.x, target.y)
					_refresh_model()
					_drain_events()
				swiping = false
	if event is InputEventMouseMotion and swiping:
		var from: Vector2 = event.position - event.relative if swipe_moved else press_at
		if not swipe_moved and from.distance_to(event.position) < 3.0:
			return
		swipe_moved = true
		var vx: float = event.velocity.x
		if is_zero_approx(vx):
			vx = event.relative.x * 60.0
		vx *= 0.12
		if trail.is_empty():
			trail.append(from)
		trail.append(event.position)
		if trail.size() > 8:
			trail.pop_front()
		trail_angled = absf(vx) >= 1.0
		trail_life = 0.09
		bridge.slash_cut(from - world.position, event.position - world.position, vx if trail_angled else 0.0)
		_refresh_model()
		_drain_events()

func _slot_near(point: Vector2, distance: float) -> int:
	for i in slot_x.size():
		if (point - world.position).distance_to(_fruit_center(i)) <= distance:
			return i
	return -1

func _tray_visible() -> bool:
	return model.phase == SANDBOX

func _tray_index(point: Vector2, allow_empty: bool) -> int:
	if not _tray_visible() or absf(point.y - RESERVE.y) > 11.0:
		return -1
	var index := roundi((point.x - RESERVE.x) / RESERVE_STEP)
	if absf(point.x - (RESERVE.x + index * RESERVE_STEP)) > RESERVE_STEP * 0.5:
		return -1
	var limit: int = model.reserve.size() + (1 if allow_empty else 0)
	return index + slot_x.size() if index >= 0 and index < limit else -1

func _seed_at(point: Vector2) -> int:
	if absf(point.y - SEEDS.y) > 10:
		return -1
	var index := roundi((point.x - SEEDS.x) / SEED_STEP)
	if index < 0 or index >= model.available_plants.size() or absf(point.x - SEEDS.x - index * SEED_STEP) > 10:
		return -1
	return int(model.available_plants[index])

func _card_rect(index: int, age: float) -> Rect2:
	var x := 95 + index * 55
	return Rect2(roundf(lerpf(437,x,minf(age/44.0,1.0))),235,43,29)

func _garden_card_rect(index: int) -> Rect2:
	return Rect2(6 + index * 63, 231, 60, 34)

func _garden_tool(id: int, item: Dictionary) -> void:
	dragged_item = id
	drag_item = item
	drag_button = MOUSE_BUTTON_LEFT
	drag_swap = false
	bridge.set_card_drag_active(true)
	_refresh_model()

func _has_chime() -> bool:
	return model.level_id in ["1-8","1-9"] and model.reserve.any(func(item): return item.type == "chime")

func _begin_drag(button: int, shift: bool) -> bool:
	if button == MOUSE_BUTTON_LEFT and model.shears_enabled and model.phase in [WAVE,SANDBOX]:
		if SHEARS_RECT.has_point(mouse):
			if model.shears_cooldown <= 0:
				_garden_tool(SHEARS, {})
			return true
		if model.phase == WAVE:
			if _has_chime() and CHIME_RECT.has_point(mouse):
				_garden_tool(CHIME, {"type":"chime","cooldown":0})
				return true
			var index := 0
			for card in model.seed_cards:
				if not card.unlocked:
					continue
				if _garden_card_rect(index).has_point(mouse):
					if card.ready:
						_garden_tool(SEED_DRAG + int(card.kind), {"type":"fruit","kind":card.kind,"stage":1,"scale":1,"hanging":true,"giant_age":0})
					return true
				index += 1
			return mouse.y >= 226
	if model.conveyor and model.phase == WAVE:
		if button == MOUSE_BUTTON_LEFT:
			for i in model.cards.size():
				var card: Dictionary = model.cards[i]
				if _card_rect(i,card.age).has_point(mouse):
					dragged_item = CARD_DRAG + int(card.id)
					drag_button = button
					drag_swap = false
					drag_item = {"type":"shears" if card.shears else "fruit","kind":card.kind,"stage":1,"scale":1.0,"hanging":true,"giant_age":0}
					return true
		return false
	if not model.can_configure and model.phase != REINFORCEMENT:
		return false
	var kind := _seed_at(mouse)
	if button == MOUSE_BUTTON_LEFT and kind >= 0:
		if model.phase == SANDBOX:
			bridge.set_card_drag_active(true)
		drag_swap = false
		dragged_item = SEED_DRAG + kind
		drag_button = button
		drag_item = {"type":"fruit", "kind":kind, "stage":1, "scale":1.0, "hanging":true, "giant_age":0}
		return true
	if model.phase == REINFORCEMENT or (model.phase == SANDBOX and button == MOUSE_BUTTON_LEFT):
		return false
	drag_swap = shift or not model.grafting
	var index := _slot_near(mouse, 19)
	if index < 0:
		index = _tray_index(mouse, false)
	if index < 0:
		return false
	var item = model.slots[index] if index < slot_x.size() else model.reserve[index - slot_x.size()]
	if item == null:
		return false
	press_at = mouse
	dragged_item = index
	drag_button = button
	drag_item = item
	return true

func _merge_preview(target: int):
	if dragged_item < 0 or drag_swap or target < 0 or not model.grafting or dragged_item in [SHEARS, CHIME]:
		return null
	if dragged_item >= CARD_DRAG:
		return JSON.parse_string(bridge.preview_card(dragged_item-CARD_DRAG,target))
	if model.phase == WAVE and model.cores < 1:
		return null
	var seed := dragged_item >= SEED_DRAG
	return JSON.parse_string(bridge.preview_graft(dragged_item - SEED_DRAG if seed else dragged_item, target, seed))

func _finish_drag() -> void:
	if dragged_item >= 0:
		var target := _slot_near(mouse, 24)
		if target < 0:
			target = _tray_index(mouse, dragged_item < slot_x.size())
		if target == dragged_item and drag_button == MOUSE_BUTTON_RIGHT and mouse.distance_to(press_at) < 4:
			bridge.split_or_clear(target)
		elif _seed_at(mouse) >= 0 and dragged_item < slot_x.size():
			bridge.remove_plant(dragged_item)
		elif target >= 0:
			if dragged_item == SHEARS:
				bridge.use_shears(target)
			elif dragged_item == CHIME:
				bridge.equip_chime(target)
			elif dragged_item >= CARD_DRAG:
				bridge.plant_card(dragged_item-CARD_DRAG,target)
			elif dragged_item >= SEED_DRAG:
				if model.phase in [WAVE, SANDBOX] and target < slot_x.size():
					if model.slots[target] == null:
						bridge.plant_seed_card(dragged_item - SEED_DRAG,target)
					else:
						bridge.graft_seed_card(dragged_item - SEED_DRAG,target)
				else:
					bridge.drop_seed(dragged_item - SEED_DRAG,target)
			elif not drag_swap and target < slot_x.size() and model.slots[target] != null \
				and model.slots[target].type == "fruit" and drag_item.type == "fruit":
				bridge.graft_plants(dragged_item, target)
			else:
				bridge.swap_plants(dragged_item, target)
	_stop_drag()
	_refresh_model()
	_drain_events()

func _stop_drag() -> void:
	bridge.set_card_drag_active(false)
	model.card_drag_active = false
	drag_button = 0
	dragged_item = -1
	drag_item = {}

func _fruit_center(index: int) -> Vector2:
	return _vec(model.slot_geometry[index].fruit_center)

func _drop_guide(index: int) -> Vector2:
	return Vector2(slot_x[index], model.trellis_y)

func _focused_fruit() -> int:
	var closest := -1
	var distance := INF
	for i in slot_x.size():
		var radius = model.slot_geometry[i].cut_radius
		var offset := (mouse - world.position).distance_to(_fruit_center(i))
		if radius != null and offset <= radius and offset < distance:
			closest = i
			distance = offset
	return closest

func _paint_hud() -> void:
	hud.draw_rect(Rect2(0, 0, 480, 26), INK)
	hud.draw_rect(Rect2(0, 26, 480, 2), Color("#466179"))
	for i in 5:
		hud.draw_texture(hearts[0 if i < model.protagonist.hp else 1], Vector2(12 + 14 * i, 7))
	if model.basket_enabled:
		hud.draw_string(FONT,Vector2(239,18),"本局金币 %dG" % model.stage_gold,HORIZONTAL_ALIGNMENT_RIGHT,117,11,GOLD)
	if huge_wave_label.visible:
		Art.draw_huge_wave_banner(hud, HUGE_WAVE_BANNER)
	if current_phase == VICTORY and model.level_id == "1-10":
		var panel := Rect2(94,65,292,123)
		hud.draw_rect(panel,INK)
		hud.draw_rect(panel,GOLD,false,2)
		var hearts_total := 0
		for hp in save.data.clears.values():
			hearts_total += int(hp)
		var collected: int = save.data.fruits.size()+save.data.companions.size()+save.data.encounters.size()
		for line in [["春季章完结 · 丰收之夜",98,19,GOLD],["春季红心   %d / 50" % hearts_total,129,14,PAPER],["果园图鉴   %d / 17" % collected,151,13,PAPER],["总金币   %dG" % save.data.gold,173,13,GOLD]]:
			hud.draw_string(FONT,Vector2(94,line[1]),line[0],HORIZONTAL_ALIGNMENT_CENTER,292,line[2],line[3])
	elif current_phase in [VICTORY, DEFEAT]:
		var won := current_phase == VICTORY
		var trim := GOLD if won else Color("#bd8382")
		hud.draw_rect(Rect2(134,76,212,108),INK)
		hud.draw_rect(Rect2(134,76,212,108),trim,false,2)
		hud.draw_string(FONT, Vector2(147,110), "果园守住了" if won else "果园失守", HORIZONTAL_ALIGNMENT_CENTER,186,18,trim)
		hud.draw_string(FONT,Vector2(174,138),"剩余生命",HORIZONTAL_ALIGNMENT_LEFT,-1,12,PAPER)
		for i in 5:
			hud.draw_texture(hearts[0 if i < model.protagonist.hp else 1],Vector2(233+15*i,127))
		if model.basket_enabled:
			var payout := "本局采摘收益 +%d 金币" % model.result_gold_earned
			hud.draw_string(FONT,Vector2(136,159), payout,HORIZONTAL_ALIGNMENT_CENTER,208,12,GOLD)
			var detail := "练习局"
			if not practice_run:
				detail = ("全额入账" if won else "保留 50%") + " · 总金币 %dG" % save.data.gold
			hud.draw_string(FONT,Vector2(136,176),detail,HORIZONTAL_ALIGNMENT_CENTER,208,10,PAPER)
	if current_phase != WAVE:
		hud.draw_rect(Rect2(0, 221, 480, 49), INK)
		hud.draw_rect(Rect2(0, 221, 480, 2), GOLD)
	elif model.shears_enabled:
		_paint_seed_bar()
	elif model.conveyor:
		hud.draw_rect(Rect2(0,231,480,39),INK)
		hud.draw_rect(Rect2(0,234,480,30),Color("#486461"))
		for x in range(-20,480,16):
			var offset := float(x)-fmod(elapsed*20,16)
			hud.draw_line(Vector2(offset,264),Vector2(offset+8,234),Color("#688373"),2)
		hud.draw_rect(Rect2(0,237,83,24),INK)
		hud.draw_string(FONT,Vector2(9,253),"传送带  %d/6" % model.cards.size(),HORIZONTAL_ALIGNMENT_LEFT,-1,11,GOLD)
		for i in model.cards.size():
			var c: Dictionary = model.cards[i]
			var rect := _card_rect(i,c.age)
			hud.draw_rect(rect,INK)
			hud.draw_rect(rect.grow(-2),Color("#f0d9ac") if c.kind<4 else Color("#dbc0ee"))
			if c.shears:
				_draw_shears(hud,rect.get_center())
				continue
			hud.draw_texture_rect(fruit_textures[int(c.kind)],Rect2(rect.get_center()-Vector2(10,10),Vector2(20,20)),false)
	else:
		hud.draw_rect(Rect2(0, 245, int(hint.get_minimum_size().x) + 24, 19), Color("#263146d9"))
	if model.can_configure or current_phase == REINFORCEMENT:
		hud.draw_string(FONT, Vector2(8, 240), "种子", HORIZONTAL_ALIGNMENT_LEFT, -1, 10, GOLD)
		for i in model.available_plants.size():
			var at := SEEDS + Vector2(i * SEED_STEP, 0)
			hud.draw_rect(Rect2(at - Vector2(10, 10), Vector2(21, 21)), Color("#435669"))
			hud.draw_texture_rect(fruit_textures[int(model.available_plants[i])], Rect2(at - Vector2(9, 9), Vector2(18, 18)), false)
	if current_phase == SANDBOX:
		_paint_tool(SHEARS_RECT, "园艺剪", true)
	if model.card_drag_active:
		hud.draw_rect(Rect2(203,4,42,18),Color("#534b68"))
		hud.draw_string(FONT,Vector2(203,17),"0.35×",HORIZONTAL_ALIGNMENT_CENTER,42,11,PAPER)
		hud.draw_rect(Rect2(1,1,478,268),Color(0.69,0.81,1,0.55+0.2*sin(elapsed*6)),false,2)
		hud.draw_rect(Rect2(4,4,472,262),Color("#dcb1ef55"),false,1)
	if current_phase == PREP:
		if not model.can_configure:
			hud.draw_string(FONT,Vector2(10,242),"战前整备",HORIZONTAL_ALIGNMENT_LEFT,-1,14,GOLD)
		hud.draw_rect(Rect2(4, 32, 57, 22 + 18 * model.preview.size()), INK)
		hud.draw_string(FONT, Vector2(10, 47), "来敌", HORIZONTAL_ALIGNMENT_LEFT, -1, 11, GOLD)
		for i in model.preview.size():
			var k := int(model.preview[i])
			var icon: Texture2D = hound_frames.patrol[0] if k == 3 else monsters[k]
			hud.draw_texture_rect(icon, Rect2(20, 50 + 18 * i, 21, 17), false)
	if _tray_visible():
		var size: int = model.reserve.size()
		var empty_target := int(current_phase == SANDBOX and size < 7)
		hud.draw_rect(Rect2(RESERVE.x - 42, RESERVE.y - 12, 31 + (size + empty_target) * RESERVE_STEP, 25), INK)
		hud.draw_string(FONT, RESERVE + Vector2(-38, 4), "备用", HORIZONTAL_ALIGNMENT_LEFT, -1, 10, GOLD)
		for i in size + empty_target:
			var at := RESERVE + Vector2(i * RESERVE_STEP, 0)
			hud.draw_rect(Rect2(at - Vector2(9, 9), Vector2(19, 19)), Color("#41516a"), false)
			if i >= size or dragged_item == i + slot_x.size():
				continue
			var item = model.reserve[i]
			var texture := bell if item.type == "chime" else fruit_textures[int(item.kind)]
			hud.draw_texture_rect(texture, Rect2(at - Vector2(8, 8), Vector2(16, 16)), false)

func _paint_tool(rect: Rect2, caption: String, shears: bool) -> void:
	hud.draw_rect(rect, Color("#334d54"))
	hud.draw_rect(rect, Color("#bca879"), false)
	if shears:
		_draw_shears(hud, rect.get_center() - Vector2(0,7))
	else:
		hud.draw_texture_rect(bell, Rect2(rect.get_center()-Vector2(7,16),Vector2(14,16)),false)
	hud.draw_string(FONT,rect.position+Vector2(0,30),caption,HORIZONTAL_ALIGNMENT_CENTER,int(rect.size.x),10,PAPER)

func _draw_shears(canvas: CanvasItem, at: Vector2) -> void:
	for side in [-1,1]:
		canvas.draw_line(at + Vector2(-side*6,-5), at+Vector2(side*4,4),PAPER,2)
		canvas.draw_circle(at+Vector2(side*5,5),3,GOLD)
		canvas.draw_circle(at+Vector2(side*5,5),1,INK)

func _paint_seed_bar() -> void:
	hud.draw_rect(Rect2(0,226,480,44), INK)
	hud.draw_rect(Rect2(0,226,480,2), Color("#97b289"))
	var index := 0
	for card in model.seed_cards:
		if not card.unlocked:
			continue
		var rect := _garden_card_rect(index)
		var kind := int(card.kind)
		hud.draw_rect(rect,Color("#3e5e55"))
		hud.draw_rect(rect,Color("#9bb69a"),false)
		hud.draw_texture_rect(fruit_textures[kind],Rect2(rect.position+Vector2(4,3),Vector2(18,17)),false)
		if not card.ready:
			var height := ceilf(32 * card.cooldown_rem / card.cooldown_max)
			hud.draw_rect(Rect2(rect.position+Vector2(1,33-height),Vector2(58,height)),Color("#152139ba"))
		hud.draw_string(FONT,rect.position+Vector2(24,15),"0G",HORIZONTAL_ALIGNMENT_LEFT,-1,10,GOLD)
		if not card.ready:
			hud.draw_string(FONT,rect.position+Vector2(38,15),"%ds" % ceili(card.cooldown_rem),HORIZONTAL_ALIGNMENT_RIGHT,19,10,PAPER)
		hud.draw_string(FONT,rect.position+Vector2(1,30),SEED_NAMES[kind],HORIZONTAL_ALIGNMENT_CENTER,58,10,PAPER)
		index += 1
	if _has_chime():
		_paint_tool(CHIME_RECT,"拖风铃",false)
	if model.hybrid_craft_enabled:
		var glow := GOLD if model.cores > 0 else PAPER
		hud.draw_string(FONT,Vector2(311,243),"嫁接灵感  %d/2" % model.cores,HORIZONTAL_ALIGNMENT_LEFT,-1,11,glow)
		for i in 2:
			var cell := Rect2(312+i*49,249,46,11)
			hud.draw_rect(cell, Color("#513b62"))
			hud.draw_rect(Rect2(cell.position+Vector2.ONE,Vector2(roundf(44*clampf((model.inspiration-i*100)/100,0,1)),9)), Color("#cf9bea"))
			hud.draw_rect(cell,glow,false)
	_paint_tool(SHEARS_RECT,"园艺剪" if model.shears_cooldown <= 0 else "%.1fs" % model.shears_cooldown,true)

func _stamp(texture: Texture2D, center: Vector2, scale: Vector2 = Vector2.ONE, tint := Color.WHITE) -> void:
	var extent := (texture.get_size() * scale).round()
	world.draw_texture_rect(texture, Rect2((center - extent / 2.0).round(), extent), false, tint)

func _ground(x: float) -> float:
	return 155.0 + 0.194 * (x - 70.0)

func _stamp_item(item: Dictionary, center: Vector2, index: int) -> void:
	if item.type == "chime":
		var cooling := float(item.cooldown) / 120.0
		var wobble := sin(elapsed * (23.0 if cooling > 0.0 else 4.0) + index)
		var tint := Color.WHITE.lerp(Color("#958a72"), cooling * 0.7)
		_stamp(bell, center + Vector2(round(wobble * (1.0 + 2.0 * cooling)), 0), Vector2.ONE, tint)
	elif item.hanging or index < 0 or model.can_configure:
		var flash: bool = item.stage == 2 and int(item.giant_age) % 104 < 5
		var kind := int(item.kind)
		var texture := green_fruits[kind] if item.stage == 0 else (fruit_flashes[kind] if flash else fruit_textures[kind])
		if model.can_configure and index >= 0 and model.phase == PREP:
			texture = fruit_textures[kind]
		var scale_factor := 1.0 if model.phase == PREP else float(item.scale)
		var pulse := 1.0
		for effect in effects:
			if effect.has("merge_slot") and effect.merge_slot == index:
				pulse += 0.28 * sin((effect.until - elapsed) / 0.32 * PI)
		_stamp(texture, center, Vector2.ONE * scale_factor * pulse)
		if kind == KATAMARI:
			var drip := fposmod(elapsed * 12 + index * 3, 10)
			world.draw_rect(Rect2(center + Vector2(3, 6 * scale_factor + floor(drip)), Vector2(2, 3)), GREEN)
		elif kind == CANDY:
			_sparkle(center + Vector2(cos(elapsed*3)*10, sin(elapsed*3)*8).round(), GOLD)
	else:
		world.draw_rect(Rect2(center.round() - Vector2(1, 2), Vector2(3, 3)), Color("#568e4f"))

func _sparkle(at: Vector2, tint: Color) -> void:
	world.draw_rect(Rect2(at - Vector2(2,0), Vector2(5,1)), tint)
	world.draw_rect(Rect2(at - Vector2(0,2), Vector2(1,5)), tint)

func _paint_juice(zone: Dictionary) -> void:
	var first := maxi(0, ceili(zone.left))
	var last := mini(480, floori(zone.right))
	var fade := clampf(float(zone.ticks_left) / 80.0, 0.0, 1.0)
	var tint: Color = [Color("#d9de5e"), Color("#8ac954"), Color("#b673e4")][int(zone.kind)]
	tint.a = 0.85 * fade
	for x in range(first, last + 1):
		var y := roundf(_ground(x))
		world.draw_rect(Rect2(x, y - 1, 1, 4), tint)
		if zone.kind == 2 and x % 13 == 0:
			world.draw_rect(Rect2(x, y - 2 - int(elapsed * 12 + x) % 4, 2, 2), Color("#edbfff"))
		if x % 17 < 5:
			world.draw_rect(Rect2(x, y, 1, 1), Color(1.0, 0.99, 0.69, 0.84 * fade))

func _paint_barricade(barrier: Dictionary) -> void:
	var at := _vec(barrier.body.pos)
	var tint := Color("#837358") if barrier.rotting else Color.WHITE
	_stamp(fruit_textures[int(barrier.body.kind)], at, Vector2.ONE * float(barrier.body.scale), tint)
	if barrier.body.stage == 2:
		world.draw_polyline(PackedVector2Array([at+Vector2(-3,-5), at+Vector2(1,-1), at+Vector2(-1,1), at+Vector2(3,6)]), INK, 2)
	for i in int(barrier.hits_left):
		world.draw_rect(Rect2(roundf(at.x) - 5 + i * 4, roundf(at.y) - 11, 3, 1), GOLD)
	if barrier.rotting:
		for i in 4:
			var rise := fposmod(float(barrier.age) * 0.1 + i * 4.0, 16.0)
			var bubble := Vector2(at.x + (i - 1.5) * 4 + sin(rise * 0.5) * 2.0, at.y - 6 - rise).round()
			world.draw_rect(Rect2(bubble, Vector2(2, 2)), Color(0.82, 0.85, 0.42, 1.0 - rise / 16.0))

func _paint_cauldron() -> void:
	var lip := _vec(model.cauldron.pos)
	_stamp(pot,lip+Vector2(0,8))
	for i in (7 if model.cauldron.brew_ticks > 0 else 2):
		var rise := fposmod(elapsed*17+i*5,19)
		world.draw_rect(Rect2((lip+Vector2(-12+i*4+sin(rise*0.3)*2,-rise)).round(),Vector2(2,2)),Color("#e4a2ff"))
	if model.cauldron.brew_ticks > 0:
		world.draw_rect(Rect2(lip+Vector2(32,-5),Vector2(25,11)),INK)
		world.draw_string(FONT,lip+Vector2(33,4),"%.1fs" % (model.cauldron.brew_ticks/120.0),HORIZONTAL_ALIGNMENT_LEFT,24,9,PAPER)
		var jump := absf(sin(model.cauldron.brew_ticks*0.06))*4
		world.draw_rect(Rect2(lip+Vector2(-12,-3-jump),Vector2(24,3)), Color("#9255ab"))
		world.draw_circle(lip+Vector2(24,1),7,INK)
		world.draw_arc(lip+Vector2(24,1),5,-PI/2,-PI/2+TAU*model.cauldron.brew_ticks/300.0,20,Color("#ebb5ff"),2)
	var emote := Vector2.ZERO
	for e in effects:
		if e.has("brew") and e.brew > 0:
			emote.y = -absf(sin((e.until-elapsed)*12))*5
	_stamp(lulucy_sprite,lip+Vector2(-26,3)+emote)
	var bar := Rect2(lip+Vector2(-27,-40),Vector2(55,14))
	world.draw_rect(bar,INK)
	world.draw_rect(Rect2(bar.position+Vector2(2,2),Vector2(51,10)),Color("#59405f"))
	world.draw_rect(Rect2(bar.position+Vector2(2,2),Vector2(roundf(51*model.cauldron.fill/100.0),10)),Color("#a755d0"))
	world.draw_string(FONT,bar.position+Vector2(7,11),"%d%%" % model.cauldron.fill,HORIZONTAL_ALIGNMENT_CENTER,40,10,PAPER)
	var vial := bar.position+Vector2(-9,0)
	world.draw_rect(Rect2(vial+Vector2(2,0),Vector2(4,6)),PAPER)
	world.draw_rect(Rect2(vial+Vector2(0,5),Vector2(8,7)),INK)
	world.draw_rect(Rect2(vial+Vector2(1,7),Vector2(6,4)),Color("#ca85f0"))

func _paint_world() -> void:
	if model.is_empty():
		return
	world.draw_rect(Rect2(0, 0, 480, 57), Color("#7cc6db"))
	world.draw_rect(Rect2(0, 57, 480, 61), Color("#93d3de"))
	world.draw_rect(Rect2(0, 118, 480, 31), Color("#b7e1dc"))
	world.draw_rect(Rect2(0, 149, 480, 121), Color("#cce8db"))
	for i in CLOUDS.size():
		var cloud: Vector3i = CLOUDS[i]
		var x := fposmod(cloud.x + cloud.z - elapsed * (2.0 + i % 2), 480 + cloud.z) - cloud.z
		world.draw_texture(clouds[i], Vector2(round(x), cloud.y))
	for i in horizons.size():
		var shift := roundi(sin(elapsed * (0.12 + i*0.07)) * (2+i))
		for wrap in [-480,0,480]:
			world.draw_texture(horizons[i], Vector2(shift+wrap,0))
		if i == 1:
			for x in range(16,480,32):
				var sway := roundi(sin(elapsed*0.8+x*0.09))
				world.draw_texture(canopy,Vector2(x-7+shift+sway,Art.hill_y(x,true)-19))
	world.draw_texture(background, Vector2.ZERO)
	if model.level_id == "1-2":
		world.draw_rect(Rect2(0,0,480,270), Color("#829ecc24"))
	elif model.level_id in ["1-9","1-10"]:
		world.draw_rect(Rect2(0,0,480,270), Color("#ff965866"))
		var lamp := Vector2(55,124)
		world.draw_circle(lamp,9+roundf(sin(elapsed*2)),Color("#ae73dd48"))
		world.draw_circle(lamp,5,Color("#cd92f17a"))
		world.draw_rect(Rect2(53,119,4,6),Color("#ffe0ff"))
		world.draw_line(Vector2(55,113),Vector2(55,118),INK)
	if model.level_id == "1-10":
		for i in 16:
			var glow := Vector2(fposmod(31*i+elapsed*3,480),78+fposmod(19*i,93)+sin(elapsed+i)*4)
			world.draw_circle(glow,3,Color("#ffc96a40"))
			world.draw_rect(Rect2(glow.round(),Vector2(2,2)),Color("#ffdd8c"))
	for i in 7:
		var petal := Vector2(fposmod(53*i+elapsed*(4+i%3),480), 79+fposmod(i*13+elapsed*2,89))
		petal.x += sin(elapsed+i)*3
		world.draw_rect(Rect2(petal.round(),Vector2(2,1)),Color("#fff4dbad"))
	for zone in model.juice_zones:
		_paint_juice(zone)
	if model.basket_enabled:
		var at := _vec(model.basket_pos)
		# The receiving shelf extends the cottage eave to the core collision point.
		world.draw_rect(Rect2(56,105,53,3),Color("#764b40"))
		world.draw_rect(Rect2(56,103,55,2),Color("#c58657"))
		world.draw_rect(Rect2(57,108,3,8),Color("#966443"))
		world.draw_line(Vector2(60,113),Vector2(69,108),Color("#89583d"),2)
		for dx in [-9,9]:
			world.draw_line(at+Vector2(dx,-10),at+Vector2(dx,-4),Color("#835c46"))

		var warm: bool = model.bodies.any(func(b): return b.stage > 0 and b.velocity[0] < 0 and _vec(b.pos).distance_to(at) < 52)
		if warm:
			world.draw_circle(at,17,Color("#ffdf8544"))
		_stamp(basket_sprite,at)
		if warm:
			world.draw_line(at-Vector2(11,4),at+Vector2(11,-4),GOLD,2)
	if model.cauldron != null:
		_paint_cauldron()
	if model.lulucy:
		var porch := Vector2(37, 137)
		_stamp(lulucy_sprite, porch)
		var wand := porch + (Vector2(15,-11) if elapsed < staff_until else Vector2(10,-8))
		world.draw_line(porch+Vector2(6,1), wand, GOLD, 2)
		world.draw_rect(Rect2(wand-Vector2(2,2), Vector2(4,4)), Color("#e6acff"))
	_paint_protagonist()
	var active: bool = model.phase in [WAVE, SANDBOX]
	var focus := _focused_fruit() if active and dragged_item < 0 and shell.page == "Game" else -1
	if focus >= 0:
		var origin := _drop_guide(focus)
		var x := origin.x
		var floor_y := roundi(_ground(x))
		for y in range(roundi(origin.y), floor_y, 6):
			world.draw_rect(Rect2(x, y, 1, mini(3, floor_y - y)), Color("#ffffff88"))
		world.draw_rect(Rect2(x - 4, floor_y, 9, 1), Color("#fff8caaa"))
	for i in slot_x.size():
		var x: float = slot_x[i]
		var item = model.slots[i]
		if (dragged_item >= 0 and model.phase != REINFORCEMENT) or (model.phase == REINFORCEMENT and item == null):
			world.draw_rect(Rect2(_fruit_center(i).round() - Vector2(10, 8), Vector2(21, 20)), Color("#fff0a9c8"), false)
		if item == null:
			world.draw_rect(Rect2(x - 1, 59, 3, 3), Color("#446252"))
		elif dragged_item != i:
			var center := _fruit_center(i)
			if item.type == "fruit":
				var geometry: Dictionary = model.slot_geometry[i]
				var hook := _vec(geometry.hook)
				var angle := -float(geometry.sway_angle)
				if geometry.is_being_gnawed:
					center.x += roundf(3*sin(elapsed*92+i))
					angle += 0.12*sin(elapsed*92+i)
				world.draw_set_transform(hook, angle)
				world.draw_line(Vector2.ZERO, Vector2(0, hook.distance_to(center)), Color("#316b46"), 2)
				world.draw_rect(Rect2(-3, 6, 3, 2), Color("#93ba55"))
				world.draw_rect(Rect2(1, 11, 3, 2), Color("#6da650"))
				world.draw_set_transform(center.round(), angle)
				_stamp_item(item, Vector2.ZERO, i)
				world.draw_set_transform(Vector2.ZERO)
				if geometry.is_being_gnawed or geometry.vine_hp < geometry.vine_max_hp:
					var bar := Rect2(hook.x-15,hook.y-14,30,6)
					world.draw_rect(bar,INK)
					world.draw_rect(Rect2(bar.position+Vector2.ONE,Vector2(ceilf(28*geometry.vine_hp/geometry.vine_max_hp),4)),Color("#ff484e") if geometry.is_being_gnawed else GREEN)
					if not geometry.is_being_gnawed:
						_sparkle(bar.end+Vector2(3,-6),GREEN)
			else:
				_stamp_item(item, center, i)
	for bait in model.baits:
		var at := _vec(bait.pos)
		var ripple := fposmod(elapsed * 0.8 + at.x, 1.0)
		world.draw_set_transform(at, atan(0.194), Vector2(1,0.23))
		world.draw_arc(Vector2.ZERO, 6 + float(bait.radius)*ripple, 0, TAU, 28, Color(1,0.68,0.85,1-ripple), 2)
		world.draw_set_transform(Vector2.ZERO)
	for barrier in model.barricades:
		_paint_barricade(barrier)
	for body in model.bodies:
		var pos := _vec(body.pos)
		if body.near_shatter:
			pos.x += roundf(sin(elapsed * 47))
		var scaling := Vector2.ONE * float(body.scale)
		if body.kind == 1 and body.velocity[1] < -300:
			scaling *= Vector2(0.86, 1.14)
		var texture := green_fruits[int(body.kind)] if body.stage == 0 else fruit_textures[int(body.kind)]
		if body.kind == PINBALL:
			texture = marble
			scaling *= 1.35
			var streak := _vec(body.velocity).normalized()
			world.draw_line((pos-streak*11).round(), (pos-streak*4).round(), Color("#fff1bdac"), 2)
		if body.kind == BUBBLE:
			var wobble := sin(elapsed*12+float(body.id))*0.07
			scaling *= Vector2(1+wobble,1-wobble) * (1.35 if body.passengers.size() else 1.0)
			if body.passengers.size():
				var captive: Dictionary = body.passengers[0]
				world.draw_set_transform(pos.round(), wobble*4)
				_stamp(monsters[int(captive.kind)], Vector2(0,sin(elapsed*21)*1.5), scaling*0.68)
				world.draw_set_transform(Vector2.ZERO)
		if body.kind == KATAMARI:
			scaling *= 1.0 + 0.15*body.passengers.size()
		if body.home_run and body.velocity[0] > 200.0:
			var direction := _vec(body.velocity).normalized()
			for i in 3:
				var streak := pos + Vector2(0, -4 + i * 4)
				world.draw_line((streak - direction * (26 - i * 3)).round(),
					(streak - direction * 7).round(), Color("#fffffff0"), 1)
		if body.rolling:
			world.draw_set_transform(pos.round(), float(body.rotation) if body.kind == KATAMARI else floorf(pos.x / 6.0) * PI / 8.0, scaling)
			world.draw_texture(texture, -texture.get_size() / 2.0)
			world.draw_set_transform(Vector2.ZERO)
		else:
			_stamp(texture, pos, scaling)
		if body.kind == KATAMARI:
			for i in body.passengers.size():
				var angle: float = float(body.rotation) + i * TAU / body.passengers.size()
				var orbit := pos + Vector2.from_angle(angle) * float(body.radius)
				world.draw_set_transform(orbit.round(), angle+PI/2)
				_stamp(monsters[int(body.passengers[i].kind)], Vector2.ZERO, Vector2.ONE * 0.68)
				world.draw_set_transform(Vector2.ZERO)
		if body.kind == 1 and body.energy_ratio < 1.0:
			for side in [-1,1]:
				var at := pos + Vector2(side * 4, -4)
				world.draw_polyline(PackedVector2Array([at, at+Vector2(-side,2), at+Vector2(side,3), at+Vector2(0,5)]), INK)
				if body.near_shatter:
					world.draw_line(at+Vector2(0,4), at+Vector2(-side*3,8), INK, 2)
					world.draw_rect(Rect2(pos+Vector2(side*3,6+int(elapsed*12)%4), Vector2(2,3)), GREEN)
	var enemies: Array = model.monsters
	if model.level_id == "1-10":
		enemies = enemies.filter(func(m): return m.kind != 6) + enemies.filter(func(m): return m.kind == 6)
	for enemy in enemies:
		if enemy.kind == 3:
			continue # The wild enemy is drawn from the hellhound snapshot.
		var pos := _vec(enemy.pos)
		if enemy.hungry:
			world.draw_string_outline(FONT, pos + Vector2(-2,-16), "!", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, 3, INK)
			world.draw_string(FONT, pos + Vector2(-2,-16), "!", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, GOLD)
		if enemy.dizzy > 0:
			_orbit_stars(pos + Vector2(0,-12), 6)
		if enemy.fragile:
			world.draw_colored_polygon(PackedVector2Array([pos+Vector2(0,-24), pos+Vector2(3,-20), pos+Vector2(0,-16), pos+Vector2(-3,-20)]), Color("#ce85ff"))
		var struck: bool = flashes.has(enemy.id)
		var squash := Vector2.ONE
		if enemy.kind == 4:
			if enemy.crouch > 0:
				squash = Vector2(1.28,0.67)
			elif _ground(pos.x)-pos.y > 20:
				_stamp(monsters[4],pos+Vector2(7,5),Vector2(1.1,0.85),Color(1,1,1,0.32))
				squash = Vector2(1.1,0.85)
		if enemy.kind == 5 and enemy.flying:
			var wing := 3 if int(elapsed*37)%2 else 7
			for dx in [-2,3]:
				world.draw_rect(Rect2(pos+Vector2(dx,-wing-3),Vector2(4,wing)),Color("#f2ffff"))
			for j in 3:
				world.draw_rect(Rect2(pos+Vector2(8+j*3,2+int(elapsed*14+j)%4),Vector2(2,1)),GOLD)
			if enemy.gnawing != null:
				_sparkle(pos+Vector2(-7,4),GOLD)
		if enemy.kind == 0:
			var lift := clampf(_ground(pos.x) - 7.0 - pos.y, 0, 7)
			squash = Vector2(1.08 - lift * 0.028, 0.87 + lift * 0.045)
		if enemy.kind == 6:
			squash *= 1.45
		var texture := monster_flashes[int(enemy.kind)] if struck else monsters[int(enemy.kind)]
		var offset := -1 if enemy.kind == 2 else (2 if enemy.kind == 0 else 3)
		_stamp(texture, pos + Vector2(0, offset), squash)
		if enemy.kind == 6:
			world.draw_colored_polygon(PackedVector2Array([pos+Vector2(-13,-13),pos+Vector2(-9,-9),pos+Vector2(-5,-16),pos+Vector2(-1,-9),pos+Vector2(3,-13),pos+Vector2(1,-5),pos+Vector2(-11,-5)]), GOLD)
			for plate in int(enemy.lid_hp):
				world.draw_line(pos+Vector2(1,-5+plate*3),pos+Vector2(13,-1+plate*3),PAPER,2)
		var lid := _shield_lid(int(enemy.lid_hp)) if enemy.kind != 6 else null
		if lid != null:
			world.draw_set_transform((pos + Vector2(0, -7)).round(), (3 - enemy.lid_hp) * 0.19)
			_stamp(lid, Vector2.ZERO)
			world.draw_set_transform(Vector2.ZERO)
		var width := 12 if enemy.kind == 0 else 16
		var bar := (pos + Vector2(-width / 2.0, -22 if enemy.kind == 6 else (-10 if enemy.kind == 0 else -14))).round()
		world.draw_rect(Rect2(bar, Vector2(width, 3)), INK)
		world.draw_rect(Rect2(bar + Vector2.ONE, Vector2(ceili((width - 2) * enemy.hp / enemy.max_hp), 1)), Color("#ed7958"))
	# Keep the candy visible among diners sharing the same stretch of slope.
	for bait in model.baits:
		var at := _vec(bait.pos)
		_stamp(fruit_textures[CANDY], at, Vector2.ONE * float(bait.scale))
		_sparkle(at + Vector2(8,-7), GOLD)
	if model.hellhound.present:
		_paint_hellhound(model.hellhound)
	if dragged_item >= 0:
		if dragged_item == SHEARS or drag_item.get("type") == "shears":
			_draw_shears(world, mouse-world.position)
		else:
			_stamp_item(drag_item, mouse - world.position, -1)
		var target := _slot_near(mouse,24)
		var preview = _merge_preview(target)
		if preview != null:
			var silhouette := _fruit_center(target).round()
			_stamp(fruit_flashes[int(preview.kind)], silhouette, Vector2.ONE*1.25, Color("#ffe5a4"))
			_stamp(fruit_textures[int(preview.kind)], silhouette)
			var at := silhouette + Vector2(-50,17)
			world.draw_rect(Rect2(at,Vector2(100,24)), INK)
			world.draw_rect(Rect2(at,Vector2(100,24)), GOLD, false)
			_stamp(fruit_textures[int(preview.kind)], at+Vector2(13,12))
			world.draw_string(FONT,at+Vector2(26,16),preview.name,HORIZONTAL_ALIGNMENT_LEFT,-1,11,PAPER)
	if trail.size() > 1:
		var tint := SLASH if trail_angled else PAPER
		tint.a = clampf(trail_life * 15, 0.0, 1.0)
		for i in range(1, trail.size()):
			if trail[i - 1].distance_to(trail[i]) > 0.2:
				world.draw_line((trail[i - 1] - world.position).round(), (trail[i] - world.position).round(),
					tint, 1.0 if i < trail.size() - 2 else 2.0)
	for effect in effects:
		var age: float = effect.until - elapsed
		var pos: Vector2 = effect.pos
		if effect.has("sonic"):
			var t := clampf(1-age/0.5,0,1)
			world.draw_arc(pos,maxf(2,t*effect.sonic),0,TAU,48,Color(1,0.79,0.33,1-t*0.68),2)
		elif effect.has("ruined"):
			_stamp(green_fruits[int(effect.ruined)],pos+Vector2(2,130*pow(0.8-age,2)),Vector2.ONE*0.75,Color("#745a63"))
		elif effect.has("brew"):
			for i in 8:
				var t := 0.9-age
				var drift := Vector2(cos(i*2.4)*(5+t*28),-4-t*(20+i*4))
				if effect.brew == 0:
					world.draw_circle((pos+drift).round(),3+int(t*3),Color("#423945"))
				else:
					_sparkle(pos+drift,Color.from_hsv(float(i)/8,0.55,1) if effect.brew==2 else Color("#da9fff"))
		elif effect.has("quake"):
			var frac := 1.0-age/0.3
			world.draw_set_transform(pos.round(),atan(0.194),Vector2(1,0.28))
			world.draw_arc(Vector2.ZERO, 4 + frac*float(effect.quake), 0, TAU, 28, Color(1,0.86,0.56,1-frac), 3)
			world.draw_set_transform(Vector2.ZERO)
		elif effect.has("rain"):
			var burst := 0.42 - age
			var shell_texture := fruit_textures[9]
			var half := floorf(shell_texture.get_width()/2.0)
			for side in [-1,1]:
				var chip := pos + Vector2(side*(6+79*burst), -40*burst+100*burst*burst)
				world.draw_set_transform(chip.round(),side*burst*4)
				var source := Rect2(0 if side < 0 else half,0,half,shell_texture.get_height())
				world.draw_texture_rect_region(shell_texture,Rect2(-source.size/2, source.size),source)
			world.draw_set_transform(Vector2.ZERO)
		elif effect.has("merge_slot"):
			for i in 6:
				_sparkle(pos + Vector2.from_angle(i*TAU/6+age)*(8+(0.32-age)*44), GOLD)
		elif effect.has("hearts"):
			var time := 1.0 - age / float(effect.hearts)
			var texture: Texture2D = effect.get("heart_texture", hearts[0])
			for i in 3:
				var rise := Vector2((i - 1) * (6 + 10 * time), -17 - 29 * time + (i % 2) * 6)
				_stamp(texture, pos + rise, Vector2.ONE * float(effect.get("heart_scale", 0.65)),
					Color(1, 1, 1, clampf(age * 4, 0, 1)))
		elif effect.has("sweat"):
			var time := 1.0 - age / float(effect.sweat)
			for i in 3:
				var offset := Vector2((i - 1) * (7 + 14 * time), -5 - 42 * time + 50 * time * time)
				_stamp(sweat, pos + offset, Vector2.ONE, Color(1, 1, 1, clampf(age * 5, 0, 1)))
		elif effect.has("lid"):
			var time := elapsed - float(effect.started)
			var offset := Vector2(145 * time, -210 * time + 270 * time * time) * Vector2(effect.direction, 1)
			world.draw_set_transform((pos + offset).round(), effect.direction * time * TAU * 2.5)
			_stamp(effect.lid, Vector2.ZERO)
			world.draw_set_transform(Vector2.ZERO)
		elif effect.has("text"):
			var at := (pos + Vector2(-3, -25 + age * 26)).round()
			var color: Color = effect.get("color", GOLD if effect.giant else PAPER)
			color.a = clampf(age * 5, 0.0, 1.0)
			world.draw_string_outline(FONT, at, effect.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 13 if effect.giant else 10, 3, INK)
			world.draw_string(FONT, at, effect.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 13 if effect.giant else 10, color)
			if effect.giant:
				world.draw_string(FONT, at + Vector2(1, 0), effect.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 13, color)
		elif effect.has("slash"):
			var vector: Vector2 = effect.slash
			var tint: Color = effect.color
			tint.a = clampf(age * 8.0, 0.0, 1.0)
			world.draw_line((pos - vector * 0.4).round(), (pos + vector).round(), tint, 2.0)
			world.draw_line((pos + vector * 0.64 + Vector2(3, 0)).round(), (pos + vector).round(), tint)
		elif effect.has("reach"):
			var reach: Vector2 = effect.reach
			var tint: Color = effect.color
			tint.a = clampf(age * 6.0, 0.0, 1.0)
			var middle := ((pos + reach) / 2.0 + Vector2(0, -12)).round()
			world.draw_polyline(PackedVector2Array([reach.round(), middle, pos.round()]), tint, 2.0)
			world.draw_rect(Rect2(pos.round() - Vector2(1, 2), Vector2(3, 5)), tint)
		else:
			var radius := roundf(5 + (0.24 - age) * 52.0)
			var color: Color = effect.color
			color.a = clampf(age * 5, 0.0, 1.0)
			world.draw_arc(pos.round(), radius, 0, TAU, 12, color, 1)

func _vec(pair: Array) -> Vector2:
	return Vector2(pair[0], pair[1])

func _shield_lid(hp: int) -> Texture2D:
	return shield_lids[3 - hp] if hp > 0 else null

func _tame_fraction(dog: Dictionary) -> float:
	return clampf(float(dog.tame_progress) / maxf(1.0, dog.tame_max), 0.0, 1.0)

func _paint_tame_bar(dog: Dictionary, pos: Vector2) -> void:
	var fraction := _tame_fraction(dog)
	var bar := Vector2(clampf(pos.x - 24, 1, 429), pos.y - 24).round()
	world.draw_rect(Rect2(bar, Vector2(50, 13)), INK)
	_stamp(pink_heart, bar + Vector2(6, 6), Vector2.ONE * 0.66)
	world.draw_rect(Rect2(bar + Vector2(12, 5), Vector2(17, 3)), Color("#6a3d60"))
	world.draw_rect(Rect2(bar + Vector2(12, 5), Vector2(roundf(17 * fraction), 3)), PINK)
	world.draw_string(FONT, bar + Vector2(31, 9), "%d%%" % roundi(fraction * 100),
		HORIZONTAL_ALIGNMENT_LEFT, -1, 8, PAPER)

func _paint_hellhound(dog: Dictionary) -> void:
	var pos := _vec(dog.pos)
	var pose: String = dog.state
	var reaction_age := 0.0
	if pose == "wild":
		pose = "patrol"
		if not wild_reaction.is_empty() and elapsed < wild_reaction.until:
			pose = wild_reaction.pose
			reaction_age = elapsed - float(wild_reaction.started)
	elif pose == "zoomies" or (pose == "patrol" and elapsed < hound_charge_until):
		pose = "charge"
	var direction := 1.0 if dog.facing_right else -1.0
	var frame := floori(elapsed * (22 if pose == "charge" else 9)) % 2
	var center := (pos + Vector2(0, 2)).round()
	var tilt := 0.0
	match pose:
		"munch", "pant":
			center.y += frame
		"dizzy":
			center.x -= direction * 8.0 * maxf(0.0, 1.0 - reaction_age / 0.18)
			tilt = -direction * sin(reaction_age * 22.0) * 0.22
			_orbit_stars(center - Vector2(0, 9), 10.0)
		"sour":
			center.x += roundf(sin(reaction_age * 70.0) * 2.0)
			tilt = sin(reaction_age * 70.0) * 0.16
	if pose == "charge":
		center.x += direction * 3
		for i in 3:
			var streak := center + Vector2(-direction * (16 + i * 3), i * 3)
			world.draw_line(streak, streak - Vector2(direction * 7, 0), PAPER)
	world.draw_set_transform(center, tilt, Vector2(direction, 1.0))
	_stamp(hound_frames[pose][frame], Vector2.ZERO)
	world.draw_set_transform(Vector2.ZERO)
	if dog.mode == "wild":
		_paint_tame_bar(dog, pos)
	elif pose == "tamed":
		_paint_tame_bar(dog, pos)
		var words := "小黑加入果园！"
		var width := FONT.get_string_size(words, HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x
		var x := roundf((480 - width) / 2)
		world.draw_rect(Rect2(x - 12, 103, width + 24, 26), INK)
		world.draw_rect(Rect2(x - 12, 103, width + 24, 1), GOLD)
		world.draw_string(FONT, Vector2(x, 121), words, HORIZONTAL_ALIGNMENT_LEFT, -1, 15, PAPER)
		_stamp(hearts[0], pos + Vector2(0, -14 + sin(elapsed * 7) * 2), Vector2.ONE * 0.65)
	else:
		var pips := (pos + Vector2(-8, -9)).round()
		for i in int(dog.max_stamina):
			var at := pips + Vector2(i * 6, 0)
			world.draw_rect(Rect2(at, Vector2(5, 4)), INK)
			world.draw_rect(Rect2(at + Vector2.ONE, Vector2(3, 2)),
				GOLD if i < dog.stamina else Color("#5b6179"))
		if pose == "nap":
			_orbit_stars(pos - Vector2(0, 14), 10.0)
			world.draw_string(FONT, pos.round() + Vector2(-13, -22), "%.1fs" % dog.nap_seconds_left,
				HORIZONTAL_ALIGNMENT_LEFT, -1, 9, INK)

func _orbit_stars(center: Vector2, radius: float) -> void:
	for i in 3:
		var angle := elapsed * 10.0 + TAU * i / 3.0
		var at := (center + Vector2(cos(angle) * radius, sin(angle) * 3.0)).round()
		world.draw_rect(Rect2(at - Vector2(0, 2), Vector2(1, 5)), GOLD)
		world.draw_rect(Rect2(at - Vector2(2, 0), Vector2(5, 1)), GOLD)
		world.draw_rect(Rect2(at, Vector2.ONE), PAPER)

func _dash_progress(age: float) -> float:
	return clampf(minf(age / 0.035, (DASH_VFX_TIME - age) / 0.09), 0.0, 1.0)

func _paint_protagonist() -> void:
	var door := _vec(model.protagonist.pos)
	var hero := door
	var charging := float(model.protagonist.home_run_charge)
	var tool_angle := -0.78
	if not dash.is_empty():
		var age := elapsed - float(dash.started)
		if age < DASH_VFX_TIME:
			var start: Vector2 = dash.from
			var finish: Vector2 = dash.target + Vector2(-12, 4)
			for delay in [0.042, 0.027, 0.012]:
				var afterimage := start.lerp(finish, _dash_progress(age - delay))
				if afterimage.distance_to(start) > 3:
					_stamp(chief_flash, afterimage, Vector2.ONE, Color(0.85, 0.95, 1.0, 0.26))
			hero = start.lerp(finish, _dash_progress(age))
			tool_angle = lerpf(-1.85, 0.55, clampf((age - 0.035) / 0.075, 0.0, 1.0))
			if age >= 0.035 and age < 0.15:
				_paint_swing_fan(finish + Vector2(4, 0), 1.0 - (age - 0.035) / 0.115)
	var flashing := int(model.protagonist.hit_flash) % 8 >= 3
	_stamp(chief_flash if flashing else chief, hero)
	if elapsed < chief_bonk_until:
		_orbit_stars(hero - Vector2(0, 11), 11.0)
	var grip := hero + Vector2(4, 3)
	var tool := (grip + Vector2.from_angle(tool_angle) * 12).round()
	world.draw_line(grip.round(), tool, Color("#805042"), 2)
	world.draw_rect(Rect2(tool - Vector2(2, 1), Vector2(4, 3)), Color("#fff3ba") if charging >= 1.0 else GOLD)
	var bar := (door + Vector2(-9, 11)).round()
	world.draw_rect(Rect2(bar, Vector2(18, 4)), INK)
	world.draw_rect(Rect2(bar + Vector2.ONE, Vector2(floorf(charging * 16), 2)),
		Color("#faffed") if charging >= 1.0 else GOLD)
	if charging >= 1.0:
		var glint := tool + Vector2(3, -3)
		var color := Color(1.0, 1.0, 0.87, 0.7 + sin(elapsed * 7.0) * 0.25)
		world.draw_rect(Rect2(glint - Vector2(0, 2), Vector2(1, 5)), color)
		world.draw_rect(Rect2(glint - Vector2(2, 0), Vector2(5, 1)), color)
	if model.protagonist.digestion_cooldown > 0:
		var bubble := (door + Vector2(16, -22)).round()
		world.draw_rect(Rect2(bubble, Vector2(13, 9)), INK)
		world.draw_rect(Rect2(bubble + Vector2.ONE, Vector2(11, 7)), PAPER)
		world.draw_rect(Rect2(bubble + Vector2(2, 9), Vector2(2, 2)), PAPER)
		for i in 3:
			var offset := int(i == floori(elapsed * 6) % 3)
			world.draw_rect(Rect2(bubble + Vector2(3 + 3 * i, 4 - offset), Vector2(2, 2)), INK)

func _paint_swing_fan(at: Vector2, opacity: float) -> void:
	var vertices := PackedVector2Array([at.round()])
	for i in 7:
		vertices.append((at + Vector2.from_angle(lerpf(-1.4, 0.75, i / 6.0)) * 24).round())
	world.draw_colored_polygon(vertices, Color(1.0, 1.0, 1.0, opacity * 0.72))
	world.draw_polyline(vertices.slice(1), Color(1.0, 1.0, 1.0, opacity), 2.0)

func _effect(event: Array, combo_hit := false) -> void:
	var pos := _vec(event[1])
	match event[0]:
		"basket":
			var gold := int(event[3])
			effects.append({"pos":pos+Vector2(12,-8),"text":"+%dG" % gold if gold else "0G","giant":gold>=30,"color":GOLD if gold else PAPER,"until":elapsed+0.94})
			if gold >= 30:
				effects.append({"pos":pos,"brew":2,"until":elapsed+0.9})
			audio.play("coins" if gold >= 30 else ("coin" if gold else "reject"))
		"vine_withered", "vine_sheared":
			_debris(pos,GREEN,14)
			_debris(pos,Color("#ba853f"),7)
			audio.play("wither" if event[0]=="vine_withered" else "gnaw")
		"brew":
			effects.append({"pos":pos,"brew":event[2],"until":elapsed+0.9})
			effects.append({"pos":pos+Vector2(16,2),"text":"+%d%%" % event[3],"color":PAPER,"giant":false,"until":elapsed+0.6})
			if event[2] == 0:
				effects.append({"pos":pos+Vector2(-26,0),"sweat":0.55,"until":elapsed+0.55})
			audio.play("ring" if event[4] else ("sour" if event[2]==0 else "heal"))
		"capture":
			effects.append({"pos":pos,"hearts":1.2,"until":elapsed+1.2})
			audio.play("tame")
		"croak":
			audio.play("croak")
		"ruined":
			effects.append({"pos":pos,"ruined":event[2],"until":elapsed+0.8})
			audio.play("munch")
		"bee_down":
			_debris(pos,GOLD,6)
		"hoof":
			shake = maxf(shake,0.9)
			audio.play("hoof")
		"card", "shears_card":
			audio.play("card")
		"synthesis":
			if shell.page == "Game" and not practice_run:
				save.commit(save.journal.discover(int(event[2])))
			effects.append({"pos":pos,"merge_slot":_slot_near(pos+world.position,8),"until":elapsed+0.32})
			audio.play("synthesis")
		"quake":
			shake = maxf(shake,2.0)
			effects.append({"pos":pos,"quake":event[2],"until":elapsed+0.3})
			audio.play("quake")
		"pop", "apple_rain":
			_debris(pos, PINK if event[0] == "pop" else GOLD, 15)
			if event[0] == "apple_rain":
				effects.append({"pos":pos,"until":elapsed+0.42,"rain":true})
			else:
				effects.append({"pos":pos,"until":elapsed+0.24,"color":PINK})
			audio.play(event[0])
		"sticky_roll", "sticky_catch", "bubble_swallow", "candy_land":
			audio.play(event[0])
		"candy_bite":
			_debris(pos, PINK, 3)
			audio.play("munch")
		"cut", "green_cut":
			var green_cut: bool = event[0] == "green_cut"
			_debris(pos, GREEN if green_cut else FRUIT_COLORS[int(event[2])], 5)
			var angled := not is_zero_approx(float(event[3]))
			effects.append({"pos": pos, "until": elapsed + 0.15,
				"slash": Vector2(float(event[3]) / 90.0, 1).normalized() * 18.0,
				"color": GREEN if green_cut else (SLASH if angled else PAPER)})
			audio.play("pinball" if int(event[2]) == PINBALL else event[0])
		"shatter":
			_debris(pos, FRUIT_COLORS[int(event[2])], 10)
		"green_splat":
			_debris(pos, Color("#86cf37"), 12)
			_debris(pos, Color("#e0ff90"), 6)
		"hit":
			for enemy in model.monsters:
				if _vec(enemy.pos).distance_to(pos) < 6.0:
					flashes[enemy.id] = elapsed + 0.095
			if not combo_hit:
				hitstop = maxf(hitstop, 0.036 if event[3] else 0.028)
			shake = maxf(shake, 2.6 if event[3] else 1.5)
			effects.append({"pos": pos, "until": elapsed + 0.56, "text": str(int(event[2])), "giant": event[3]})
			_debris(pos, GOLD if event[3] else Color("#fff6d7"), 8)
			audio.play("hit")
		"die":
			_debris(pos, Color("#84ae55"), 13)
		"bounce":
			effects.append({"pos": pos, "until": elapsed + 0.24, "color": Color("#f4ffae")})
			_debris(pos, Color("#c4e584"), 8)
		"combo_bounces":
			audio.play_combo(int(event[2]), int(event[4]) == PINBALL)
			if event[3]:
				hitstop = maxf(hitstop, COMBO_HITSTOP)
		"knock":
			_debris(pos, Color("#c1ec8b"), 7)
		"ring":
			effects.append({"pos":pos,"until":elapsed+0.5,"sonic":event[2]})
			_debris(pos, GOLD, 14)
			audio.play("ring")
		"bowl":
			shake = maxf(shake, 1.7)
			_debris(pos, Color("#e4a86d"), 10)
			audio.play("bowl")
		"bite":
			_debris(pos, Color("#efb275"), 5)
			audio.play("bonk")
		"rot":
			_debris(pos, GREEN, 11)
		"chief_hit":
			hitstop = maxf(hitstop, 0.04)
			shake = maxf(shake, 3)
			_debris(pos, Color("#ef795f"), 14)
			audio.play("hit")
		"heal":
			var hero := _vec(model.protagonist.pos)
			effects.append({"pos": hero, "until": elapsed + 0.65,
				"text": "+1", "giant": true, "color": GREEN})
			effects.append({"pos": pos, "until": elapsed + 0.15, "reach": hero + Vector2(7, -6), "color": GREEN})
			_debris(hero - Vector2(0, 8), GREEN, 12)
			audio.play("heal")
		"bonk":
			chief_bonk_until = elapsed + 0.65
			_debris(_vec(model.protagonist.pos) - Vector2(0, 6), Color("#c6f1ff"), 8)
			audio.play("bonk")
		"home_run":
			dash = {"from": _vec(event[2]), "target": pos, "started": elapsed}
			hitstop = maxf(hitstop, 0.05)
			shake = maxf(shake, 2.0)
			_debris(pos, Color.WHITE, 11)
			audio.play("home_run")
		"shield":
			effects.append({"pos": pos, "until": elapsed + 0.24, "color": Color("#fff1ba")})
		"shield_lid_dent":
			_debris(pos, GOLD, 8)
			audio.play("shield_lid_dent", 0.84 + float(event[2]) * 0.08)
		"shield_lid_break":
			var direction := 1.0 if pos.x >= 240 else -1.0
			effects.append({"pos": pos, "started": elapsed, "until": elapsed + 1.4,
				"lid": _shield_lid(1), "direction": direction})
			_debris(pos, PAPER, 12)
			audio.play("shield_lid_break")
		"tame_progress":
			_debris(pos, PINK, 5)
		"wild_pant":
			_set_wild_reaction("pant", 0.60)
		"wild_munch":
			var giant: bool = event[2] == 2
			_set_wild_reaction("munch", 1.10)
			effects.append({"pos": pos, "until": elapsed + 1.10, "hearts": 1.10,
				"heart_texture": pink_heart, "heart_scale": 1.25 if giant else 0.72})
			audio.play("munch", 0.8 if giant else 1.0)
		"wild_dizzy":
			_set_wild_reaction("dizzy", 0.45)
			audio.play("bonk")
		"wild_sour":
			_set_wild_reaction("sour", 0.36)
			effects.append({"pos": pos, "until": elapsed + 0.48, "sweat": 0.48})
			audio.play("sour")
		"tamed", "hellhound_revived":
			var duration := 0.95 if event[0] == "tamed" else 0.65
			if event[0] == "tamed":
				wild_reaction.clear()
				if model.level_id == "1-1" and not practice_run:
					save.commit(save.journal.discover(14))
			effects.append({"pos": pos, "until": elapsed + duration, "hearts": duration})
			_debris(pos - Vector2(0, 8), GOLD, 10)
			_debris(pos - Vector2(0, 8), PAPER, 6)
			if event[0] == "hellhound_revived":
				audio.play("heal")
			elif current_phase != VICTORY:
				audio.play("tame")
		"hellhound_charge":
			hound_charge_until = elapsed + 0.12
			_debris(pos + Vector2(0, 8), Color("#b78c68"), 6)
			audio.play("charge")
		"shove", "header", "zoomies", "shell":
			_debris(pos, GREEN if event[0] == "header" else GOLD, 8)
			audio.play("bonk")
		"oil":
			staff_until = elapsed + 0.42
			effects.append({"pos":pos, "reach":Vector2(52,126), "until":staff_until, "color":Color("#dba7ff")})
		"fragile":
			_debris(pos, Color("#c886ff"), 14)
			effects.append({"pos":pos, "until":elapsed+0.24, "color":Color("#edbfff")})
		"hellhound_nap":
			hound_charge_until = 0.0
			audio.play("bonk")

func _set_wild_reaction(pose: String, duration: float) -> void:
	wild_reaction = {"pose": pose, "started": elapsed, "until": elapsed + duration}

func _debris(at: Vector2, color: Color, count: int) -> void:
	var particles := CPUParticles2D.new()
	particles.position = at
	particles.emitting = false
	particles.use_fixed_seed = true
	particles.seed = absi(hash([at.round(), color, count]))
	particles.one_shot = true
	particles.explosiveness = 1.0
	particles.lifetime = 0.32
	particles.amount = count
	particles.direction = Vector2.UP
	particles.spread = 115
	particles.gravity = Vector2(0, 285)
	particles.initial_velocity_min = 25
	particles.initial_velocity_max = 89
	particles.scale_amount_min = 1.1
	particles.scale_amount_max = 2.6
	particles.color = color
	world.add_child(particles)
	particles.finished.connect(particles.queue_free)
	particles.emitting = true
