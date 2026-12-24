-- Gabe Engine's gabe.* API (crates/gabe-core/src/scripting.rs, the prelude it loads),
-- copied as it is so patches run the same here and in the engine. GabeLogic's own
-- additions are at the end.
function gabe.key(name) return gabe._keys[name] == true end
-- Expect (a check written in Logic): counts passes and failures
-- per check, and tells the Console when a check's answer changes
-- (so one inside Every frame does not fill it).
function gabe.expect(ok, what, when)
    what = tostring(what or "a check")
    local e = gabe._expects[what]
    if e == nil then
        e = { passed = 0, failed = 0, first_failed = -1, order = gabe._expect_n, by_end = (when == "end") }
        gabe._expect_n = gabe._expect_n + 1
        gabe._expects[what] = e
    end
    local good = (ok and true) or false
    if good then
        e.passed = e.passed + 1
    else
        e.failed = e.failed + 1
        if e.first_failed < 0 then e.first_failed = gabe._time or 0 end
    end
    if e.last ~= good and not (e.by_end and not good) then
        if good then
            gabe.log("✓ " .. what)
        else
            gabe.log(string.format("✗ expected: %s (at %.2f s)", what, gabe._time or 0))
        end
    end
    e.last = good
    return good
end
function gabe.time() return gabe._time end
-- The mouse over the game view: across (0 left, 1 right) and
-- up (0 bottom, 1 top); what it points at (its id after a hash, "" if
-- nothing); a gamepad's stick or trigger (-1..1, 0..1).
function gabe.mouse() return gabe._mouse.x or 0.5, gabe._mouse.y or 0.5 end
function gabe.mouse_thing() return gabe._mouse.thing or "" end
function gabe.mouse_on(name)
    local e = gabe._entities[name]
    return e ~= nil and gabe._mouse.id == e.id
end
function gabe.pad(axis) return gabe._pad[string.lower(tostring(axis))] or 0 end
function gabe.find(name)
    local e = gabe._entities[name]
    if e == nil then return nil end
    return { x = e.x, y = e.y, z = e.z, yaw = e.yaw }
end
-- The nearest point of a thing's box to `me` (its middle when
-- it has no box), and the distance to it.
-- Where `me` is in the world (its own position plus where its
-- folder or holder puts it).
local function wpos(me)
    return me.x + (me._ox or 0), me.y + (me._oy or 0), me.z + (me._oz or 0)
end
gabe._wpos = wpos
local function nearest(me, name)
    local e = gabe._entities[name]
    if e == nil then return nil end
    if e.minx == nil then return e.x, e.y, e.z end
    local function c(v, a, b) if v < a then return a elseif v > b then return b else return v end end
    local mx, my, mz = wpos(me)
    return c(mx, e.minx, e.maxx), c(my, e.miny, e.maxy), c(mz, e.minz, e.maxz)
end
function gabe.distance(me, name)
    local x, y, z = nearest(me, name)
    if x == nil then return math.huge end
    local mx, my, mz = wpos(me)
    return math.sqrt((x - mx) ^ 2 + (y - my) ^ 2 + (z - mz) ^ 2)
end
function gabe.inside(me, name) return gabe.distance(me, name) < 1e-4 end
-- Is someone standing on (or in) this area now? `who`: a name
-- or #id; nil, "" or "anyone": any character. A plane at any
-- angle counts (over stairs, a roof).
function gabe.stepped_on(me, who)
    local key = me
    if type(me) == "table" then key = '#' .. tostring(me.id) end
    local row = gabe._on and gabe._on[key]
    if row == nil then return false end
    if who == nil or who == "" or who == "anyone" then return row._any == true end
    return row[who] == true
end
-- Line of sight over the boxes of solid things (walls, crates):
-- a straight line from the eyes to the middle of the thing.
local function inbox(e, x, y, z)
    return x >= e.minx and x <= e.maxx and y >= e.miny and y <= e.maxy and z >= e.minz and z <= e.maxz
end
local function crosses(e, x0, y0, z0, dx, dy, dz)
    local t0, t1 = 0, 1
    for _, a in ipairs({ { x0, dx, e.minx, e.maxx }, { y0, dy, e.miny, e.maxy }, { z0, dz, e.minz, e.maxz } }) do
        local o, d, lo, hi = a[1], a[2], a[3], a[4]
        if math.abs(d) < 1e-9 then
            if o < lo or o > hi then return false end
        else
            local u, v = (lo - o) / d, (hi - o) / d
            if u > v then u, v = v, u end
            if u > t0 then t0 = u end
            if v < t1 then t1 = v end
            if t0 > t1 then return false end
        end
    end
    return true
end
function gabe.sees(me, name, range, angle)
    local t = gabe._entities[name]
    if t == nil then return false end
    local mine = gabe._entities['#' .. tostring(me.id)]
    local mx, my, mz = wpos(me)
    local ey = (mine and mine.maxy) and (mine.miny + (mine.maxy - mine.miny) * 0.9) or my
    local ty = t.miny and (t.miny + t.maxy) / 2 or t.y
    local dx, dy, dz = t.x - mx, ty - ey, t.z - mz
    if math.sqrt(dx * dx + dy * dy + dz * dz) > (range or 10) then return false end
    local flat = math.sqrt(dx * dx + dz * dz)
    local half = (angle or 120) / 2
    if flat > 1e-3 and half < 180 then
        local fx, fz = math.sin(math.rad(me.yaw or 0)), math.cos(math.rad(me.yaw or 0))
        if (dx * fx + dz * fz) / flat < math.cos(math.rad(half)) then return false end
    end
    for k in pairs(gabe._solid) do
        local e = gabe._entities[k]
        -- Not what one stands in or on (the stairs under them).
        if e and e ~= t and e ~= mine and e.minx and not inbox(e, t.x, ty, t.z) and not inbox(e, mx, ey, mz)
            and crosses(e, mx, ey, mz, dx, dy, dz) then
            return false
        end
    end
    return true
end
-- `who`: another character (by name or id) plays it; none or
-- itself: this one.
local function other(me, who)
    if who == nil or who == "" or who == me then return nil end
    local w = tostring(who)
    if me and (w == ('#' .. tostring(me.id)) or w == me.name) then return nil end
    return w
end
function gabe.play(me, name, loop, who, hold)
    local o = other(me, who)
    if o then
        table.insert(gabe._cmds, { what = "play", target = o, name = tostring(name or ""), a = loop == true, hold = hold == true })
    else
        me._play = { name = name, loop = loop == true, hold = hold == true }
    end
end
function gabe.stop_movement(me, who)
    local o = other(me, who)
    if o then table.insert(gabe._cmds, { what = "stop_movement", target = o }) else me._play = false end
end
-- A movement on the arms only, over what the body does.
function gabe.play_arms(me, name, loop, who)
    local o = other(me, who) or (me and ('#' .. tostring(me.id))) or ""
    table.insert(gabe._cmds, { what = "play_arms", target = o, name = tostring(name or ""), a = loop == true })
end
-- A hand on a thing or on a part of the body, for a while.
function gabe.hand_to(me, hand, thing, part, secs, ease, who)
    local o = other(me, who) or (me and ('#' .. tostring(me.id))) or ""
    table.insert(gabe._cmds, { what = "hand_to", target = o, hand = tostring(hand or "either"), thing = tostring(thing or ""), part = tostring(part or ""), a = tonumber(secs) or 2, b = tonumber(ease) or 0.3 })
end
function gabe.walk_to(me, name, speed)
    local e = gabe._entities[name]
    if e == nil then me.move = nil return false end
    local mx, _, mz = wpos(me)
    local dx, dz = e.x - mx, e.z - mz
    local d = math.sqrt(dx * dx + dz * dz)
    if gabe.distance(me, name) < 0.35 or d < 0.35 then me.move = nil return true end
    local s = speed or 1.4
    -- Straight at it; the engine turns this round walls
    -- (it knows the goal: gx, gy, gz).
    me.move = { x = dx / d * s, z = dz / d * s, gx = e.x, gy = e.y, gz = e.z }
    return false
end
-- Later: gabe.after(self, seconds, function() ... end).
-- `update` runs what is due (`gabe.run_timers`, which a Logic
-- graph with a Wait box calls first thing).
-- Examine up close: the engine holds the thing up until it is put
-- down; `fn` (the rest of the chain) runs after that.
-- Read a document: a page on the screen until it is put down
-- (waits as Examine up close does).
function gabe.read(me, text, fn)
    gabe._read = tostring(text or "")
    gabe._examining = true
    if fn ~= nil and type(me) == "table" then
        me._timers = me._timers or {}
        table.insert(me._timers, { at = gabe._time, after_examine = true, fn = fn })
    end
end
function gabe.examine(me, thing, words, fn)
    gabe._examine = { thing = tostring(thing or ""), words = tostring(words or "") }
    gabe._examining = true
    if fn ~= nil and type(me) == "table" then
        me._timers = me._timers or {}
        table.insert(me._timers, { at = gabe._time, after_examine = true, fn = fn })
    end
end
function gabe.after(me, secs, fn)
    me._timers = me._timers or {}
    table.insert(me._timers, { at = gabe._time + (secs or 0), fn = fn })
end
function gabe.run_timers(me)
    local list = me._timers
    if list ~= nil then
        me._timers = {}
        for _, t in ipairs(list) do
            -- (After Examine up close: once it is put down.)
            if gabe._time >= t.at and not (t.after_examine and gabe._examining) then t.fn() else table.insert(me._timers, t) end
        end
    end
    -- Moves and turns spread over time: this frame's share.
    local tw = me._tweens
    if tw ~= nil then
        me._tweens = {}
        for _, w in ipairs(tw) do
            local f = w.secs <= 0 and 1 or math.min(1, (gabe._time - w.start) / w.secs)
            local step = f - w.done
            if step > 0 then
                if w.deg ~= 0 then gabe.turn_by(w.name, w.deg * step) end
                if w.x ~= 0 or w.y ~= 0 or w.z ~= 0 then gabe.move_by(w.name, w.x * step, w.y * step, w.z * step) end
                w.done = f
            end
            if f < 1 then table.insert(me._tweens, w) end
        end
    end
end
function gabe.move_over(me, name, x, y, z, secs)
    me._tweens = me._tweens or {}
    table.insert(me._tweens, { name = name, x = x or 0, y = y or 0, z = z or 0, deg = 0, secs = secs or 1, start = gabe._time, done = 0 })
end
function gabe.turn_over(me, name, deg, secs)
    me._tweens = me._tweens or {}
    table.insert(me._tweens, { name = name, x = 0, y = 0, z = 0, deg = deg or 0, secs = secs or 1, start = gabe._time, done = 0 })
end
-- Changes to other things, applied by the engine after the call.
local function cmd(what, name, a, b, c)
    table.insert(gabe._cmds, { what = what, target = name, a = a, b = b, c = c })
end
function gabe.move_by(name, x, y, z) cmd("move_by", name, x or 0, y or 0, z or 0) end
function gabe.turn_by(name, deg) cmd("turn_by", name, deg or 0) end
function gabe.set_visible(name, on) cmd("visible", name, on ~= false) end
function gabe.set_active(name, on) cmd("active", name, on ~= false) end
-- What the player carries (evidence, keys, notes): shared
-- numbers named "carrying: <name>", so they go with Go to
-- scene and into saved games.
local function carried_name(t)
    local e = gabe._entities[t]
    if type(e) == "table" and e.name then return e.name end
    return tostring(t)
end
function gabe.pick_up(thing)
    gabe.set_visible(thing, false)
    gabe._vars["carrying: " .. carried_name(thing)] = 1
end
function gabe.carrying(thing)
    return (tonumber(gabe._vars["carrying: " .. carried_name(thing)]) or 0) > 0
end
function gabe.drop(thing, put_back)
    gabe._vars["carrying: " .. carried_name(thing)] = nil
    if put_back then gabe.set_visible(thing, true) end
end
function gabe.carried()
    local out = {}
    for k, v in pairs(gabe._vars) do
        local name = string.match(k, "^carrying: (.+)$")
        if name and (tonumber(v) or 0) > 0 then out[#out + 1] = name end
    end
    table.sort(out)
    return out
end
-- Things carried are not lying in the scene (opened again by
-- Load the game, or come back to).
function gabe._hide_carried()
    for _, name in ipairs(gabe.carried()) do gabe.set_visible(name, false) end
end
function gabe.show_carried(secs)
    local list = gabe.carried()
    local text = #list == 0 and "You carry nothing." or ("You carry: " .. table.concat(list, ", ") .. ".")
    gabe.hide_text("carried")
    gabe.show_text(text, secs or 4, "middle", "carried")
end
-- On if it was off, off if it was on (a flashlight, a lamp).
function gabe.toggle_active(name) cmd("toggle", name) end
-- Logic boxes in play note when they run (the canvas lights them).
function gabe._ran(me, box) table.insert(gabe._trace, { me and (me._key or me.id) or 0, box }) end
-- GabeLogic (gabelogic/): each value box notes what it gave, for
-- the canvas to show on its wires; the value goes on unchanged.
gabe._NIL = "\0nil"
function gabe._w(me, box, v)
    local k = tostring(me and (me._key or me.id) or 0) .. ":" .. tostring(box)
    if v == nil then gabe._wires[k] = gabe._NIL else gabe._wires[k] = v end
    return v
end
-- GabeLogic's helpers for its own boxes (Smooth, Place of, Mix
-- colours), as in its runtime (gabe-patch-run/src/prelude.luau).
function gabe.smooth(me, key, target, secs)
    me._smooth = me._smooth or {}
    local now = gabe._time
    local s = me._smooth[key]
    if s == nil then
        me._smooth[key] = { v = target, t = now }
        return target
    end
    local dt = now - s.t
    s.t = now
    local k = (secs or 0) <= 0 and 1 or (1 - math.exp(-dt * 3 / secs))
    s.v = s.v + (target - s.v) * k
    return s.v
end
function gabe.place(name)
    local e = gabe._entities[name]
    if e == nil then return { x = 0, y = 0, z = 0 } end
    return { x = e.x, y = e.y, z = e.z }
end
function gabe.mix(a, b, t)
    t = math.max(0, math.min(1, t or 0.5))
    return { r = a.r + (b.r - a.r) * t, g = a.g + (b.g - a.g) * t, b = a.b + (b.b - a.b) * t }
end
-- GabeLogic 1.2: lists, remembering and weighted picks (the boxes Item of
-- list, Random item, List has, Remember, Remembered, Add to remembered
-- list, Random pick).
function gabe.item(list, n)
    if type(list) ~= "table" or #list == 0 then return nil end
    n = math.floor(tonumber(n) or 1)
    return list[((n - 1) % #list) + 1]
end
function gabe.any_item(list)
    if type(list) ~= "table" or #list == 0 then return nil end
    return list[math.random(#list)]
end
function gabe.has(list, v)
    if type(list) ~= "table" then return false end
    for _, x in ipairs(list) do
        if x == v then return true end
    end
    return false
end
function gabe.remember(me, name, v)
    me._mem = me._mem or {}
    me._mem[tostring(name)] = v
end
function gabe.recall(me, name, default)
    local v = me._mem and me._mem[tostring(name)]
    if v == nil then return default end
    return v
end
function gabe.add_to(me, name, v)
    me._mem = me._mem or {}
    local l = me._mem[tostring(name)]
    if type(l) ~= "table" then
        l = {}
        me._mem[tostring(name)] = l
    end
    table.insert(l, v)
end
function gabe.weighted(...)
    local w = { ... }
    local total = 0
    for _, x in ipairs(w) do total = total + math.max(0, tonumber(x) or 0) end
    if total <= 0 then return 1 end
    local r = math.random() * total
    for i, x in ipairs(w) do
        r = r - math.max(0, tonumber(x) or 0)
        if r < 0 then return i end
    end
    return #w
end
function gabe.push(name, x, y, z) cmd("push", name, x or 0, y or 0, z or 0) end
-- Things made while playing: a copy of `what` at `at` (a body
-- part of it when `part` names one), gone after `life` s (0:
-- stays). Its name is given back, for a Throw to use.
gabe._copies = 0
function gabe.copy(me, what, at, part, life)
    gabe._copies = gabe._copies + 1
    local name = "copy:" .. gabe._copies
    table.insert(gabe._cmds, { what = "copy", target = what, at = at or (me and ('#' .. me.id)) or '', part = part or "", a = tonumber(life) or 0, name = name })
    if me then me.copy = name end
    return name
end
-- A prefab of this project brought into play at `at` (a
-- bridge that appears, a wave of crates); its name is given
-- back and kept as `me.copy`, like a copy's.
function gabe.bring(me, prefab, at, life)
    gabe._copies = gabe._copies + 1
    local name = "copy:" .. gabe._copies
    table.insert(gabe._cmds, { what = "bring", target = at or (me and ('#' .. me.id)) or '', prefab = tostring(prefab or ""), a = tonumber(life) or 0, name = name })
    if me then me.copy = name end
    return name
end
function gabe.limp(me, who, part, secs, push)
    table.insert(gabe._cmds, { what = "limp", target = who or (me and ('#' .. me.id)) or "", part = part or "", a = tonumber(secs) or 0.3, b = tonumber(push) or 20 })
end
-- Any property of a thing (Set property): position, rotation,
-- size, colour, visible, active, shadow.
function gabe.set_prop(name, prop, x, y, z)
    table.insert(gabe._cmds, { what = "set_prop", target = name, prop = tostring(prop or ""), a = tonumber(x) or 0, b = tonumber(y) or 0, c = tonumber(z) or 0 })
end
-- The play camera focuses on a thing (nil or "": its own focus
-- again), the change taking so many seconds (a focus pull).
function gabe.focus_on(name, secs)
    table.insert(gabe._cmds, { what = "focus_on", target = name or "", a = tonumber(secs) or 0.6 })
end
-- Vertigo (dolly zoom): the lens widens so many times (1: back
-- as it was) over so many seconds, the character the same size.
-- Cracks grow in a pane (glass, a mirror) to so much (0..1)
-- over so many seconds.
function gabe.crack(name, amount, secs)
    table.insert(gabe._cmds, { what = "crack", target = name, a = tonumber(amount) or 0.5, b = tonumber(secs) or 0.4 })
end
-- The play camera cuts to a camera and stays (nil or "": back
-- to the usual camera).
function gabe.cut_to(name)
    table.insert(gabe._cmds, { what = "cut_to", target = name or "" })
end
-- A character gets into a car (the one named, or the nearest
-- within so many metres), out of it, or either ("toggle").
function gabe.drive(me, who, car, how, near)
    local w = who
    if w == nil or w == "" then w = me and ('#' .. me.id) or "" end
    table.insert(gabe._cmds, { what = "drive", target = w, car = tostring(car or ""), how = tostring(how or "toggle"), a = tonumber(near) or 4 })
end
-- The game switches mode: first_person, third_person, top_down,
-- isometric, side_on, side_depth, drive (into car, or the
-- nearest), walk.
-- A car mended: as new (pieces fallen off stay off).
function gabe.repair_car(me, car)
    local w = car
    if w == nil or w == "" then w = me and ('#' .. me.id) or "" end
    table.insert(gabe._cmds, { what = "repair_car", target = w })
end
function gabe.switch_mode(me, who, mode, car)
    local w = who
    if w == nil or w == "" then w = me and ('#' .. me.id) or "" end
    table.insert(gabe._cmds, { what = "switch_mode", target = w, how = tostring(mode or ""), car = tostring(car or "") })
end
-- The play camera's next change of shot glides over so many
-- seconds instead of cutting.
function gabe.camera_glide(secs)
    table.insert(gabe._cmds, { what = "camera_glide", target = "", a = tonumber(secs) or 1 })
end
-- How a fixed camera moves: "still", "pan", "zoom" (pan, tilt
-- and zoom) or "follow" (holds, then follows).
-- A sprite sheet's frames: from `first`, `count` of them, `fps` a
-- second; turned round (true/false; nil keeps it).
function gabe.frames(name, first, count, fps, flip)
    local f = -1
    if flip == true then f = 1 elseif flip == false then f = 0 end
    table.insert(gabe._cmds, { what = "frames", target = name, a = tonumber(first) or 0, b = tonumber(count) or 1, c = tonumber(fps) or 8, d = f })
end
function gabe.camera_moves(name, how)
    table.insert(gabe._cmds, { what = "camera_moves", target = name, how = how or "still" })
end
function gabe.vertigo(amount, secs)
    table.insert(gabe._cmds, { what = "vertigo", target = "", a = tonumber(amount) or 1.8, b = tonumber(secs) or 1.5 })
end
-- What a thing is now (Property of): x, y, z (its place), turn.
function gabe.prop(name, p)
    local e = gabe._entities[name]
    if e == nil then return 0 end
    if p == "turn" or p == "yaw" or p == "rotation" then return e.yaw end
    return tonumber(e[p]) or 0
end
-- Cut a thing's joints (a rope cut through, a chain shot).
function gabe.snap(name)
    table.insert(gabe._cmds, { what = "snap", target = name })
end
function gabe.fall(me, who, secs, push, get_up)
    table.insert(gabe._cmds, { what = "fall", target = who or (me and ('#' .. me.id)) or "", a = tonumber(secs) or 2, b = tonumber(push) or 40, get_up = tostring(get_up or "") })
end
-- The game's language ("pt", "es"; "" as written): its code now,
-- and a change of it (texts and subtitles from languages/).
function gabe.language() return gabe._lang or "" end
function gabe.set_language(code)
    table.insert(gabe._cmds, { what = "language", target = tostring(code or "") })
end
-- A puff of particles where a thing is: sparks, dust, smoke...
function gabe.burst(thing, look, count)
    table.insert(gabe._cmds, { what = "burst", target = thing, part = tostring(look or "Sparks"), a = tonumber(count) or 30 })
end
-- Break apart: its pieces fall, pushed out at `push` m/s.
function gabe.break_apart(thing, push)
    table.insert(gabe._cmds, { what = "break_apart", target = thing, a = tonumber(push) or 2 })
end
function gabe.throw(me, what, at, secs, part)
    table.insert(gabe._cmds, { what = "throw", target = what, at = at or "", a = tonumber(secs) or 0.8, part = part or "" })
end
-- Numbers every script shares (a score, lives, "is it open").
function gabe.get(name) return tonumber(gabe._vars[name]) or 0 end
function gabe.set(name, v) gabe._vars[name] = tonumber(v) or 0 end
function gabe.add(name, n) gabe._vars[name] = gabe.get(name) + (tonumber(n) or 1) end
-- Numbers of each thing (a character's health, balance): kept
-- under the thing's id, so two guards have a health each.
local function owner(thing)
    if type(thing) == "table" then return '#' .. tostring(thing.id) end
    local t = tostring(thing or "")
    if t:sub(1, 1) == '#' then return t end
    local e = gabe._entities[t]
    if e and e.id then return '#' .. tostring(e.id) end
    return t
end
function gabe.its(thing, name)
    local m = gabe._mine[owner(thing)]
    return m and tonumber(m[name]) or 0
end
-- Whether it was ever given (Its number falls to waits for it).
function gabe.has_its(thing, name)
    local m = gabe._mine[owner(thing)]
    return m ~= nil and m[name] ~= nil
end
function gabe.set_its(thing, name, v)
    local k = owner(thing)
    gabe._mine[k] = gabe._mine[k] or {}
    gabe._mine[k][name] = tonumber(v) or 0
end
function gabe.add_its(thing, name, n) gabe.set_its(thing, name, gabe.its(thing, name) + (tonumber(n) or 1)) end
-- Text on the game screen. The same text in the same place is
-- one line (ten coins showing "Score: {score}" show it once);
-- secs 0 or nil: until hidden. `owner` (an entity id) lets
-- that thing hide what it showed.
function gabe.show_text(text, secs, where, owner)
    local s = tonumber(secs) or 0
    local w = where or "middle"
    gabe._shown[w .. "\0" .. tostring(text)] = { text = tostring(text), where = w, till = s > 0 and (gabe._time + s) or nil, at = gabe._time, owner = owner }
end
function gabe.hide_text(owner)
    for k, t in pairs(gabe._shown) do
        if owner == nil or t.owner == owner then gabe._shown[k] = nil end
    end
end
-- Put a thing where another is, or back where it started.
function gabe.put_at(name, place)
    local e = gabe._entities[name]
    if e == nil then return end
    local p = nil
    if place ~= nil and place ~= "" then p = gabe._entities[place] else p = gabe._starts[name] end
    if p == nil then return end
    cmd("move_by", name, p.x - e.x, p.y - e.y, p.z - e.z)
end
function gabe.restart() gabe._restart = true end
function gabe.go_to(scene) gabe._goto = tostring(scene or "") end
function gabe.mood(name, seconds) gabe._mood = tostring(name or ""); gabe._mood_s = tonumber(seconds) or 3 end
function gabe.save_game(slot)
    slot = tostring(slot or "1")
    if slot == "" then slot = "1" end
    gabe._save = slot
    gabe._saves[slot] = true
    -- The numbers as they are now (a later change this frame
    -- is not saved).
    local now = {}
    for k, v in pairs(gabe._vars) do now[k] = v end
    gabe._save_vars = now
end
function gabe.load_game(slot)
    slot = tostring(slot or "1")
    if slot == "" then slot = "1" end
    gabe._load = slot
end
-- A menu on the game screen (Show a menu): a title over buttons,
-- choices split at "|". The engine lights and chooses; the
-- choice is there for one frame (Menu choice, The choice).
function gabe.menu(title, choices)
    local items = {}
    for s in string.gmatch(tostring(choices or ""), "[^|]+") do
        local t = s:match("^%s*(.-)%s*$")
        if t ~= "" then items[#items + 1] = t end
    end
    if #items == 0 then gabe._menu = nil return end
    gabe._menu = { title = tostring(title or ""), items = items }
end
function gabe.hide_menu() gabe._menu = nil end
-- A bar on the game screen (Show a bar): how full a shared
-- number is (health of 100), live, top left; by its label.
function gabe.bar(label, number, max, colour)
    label = tostring(label or "")
    if label == "" then return end
    local old = gabe._bars[label]
    gabe._bars[label] = { number = tostring(number or label), max = tonumber(max) or 100,
        colour = tostring(colour or "red"), at = old and old.at or gabe._time }
end
-- A picture on the game screen (Show a picture), by its file;
-- secs 0: until hidden.
function gabe.picture(file, where, size, secs)
    file = tostring(file or "")
    if file == "" then return end
    local s = tonumber(secs) or 0
    gabe._pics[file] = { where = tostring(where or "middle"), size = tonumber(size) or 0.5,
        till = s > 0 and (gabe._time + s) or nil, at = gabe._time }
end
function gabe.hide_picture(file)
    file = tostring(file or "")
    if file == "" then gabe._pics = {} else gabe._pics[file] = nil end
end
function gabe.hide_bar(label)
    label = tostring(label or "")
    if label == "" then gabe._bars = {} else gabe._bars[label] = nil end
end
-- The screen fades to a colour (1: all of it) over secs, from
-- where it is now (Fade the screen; to 0 fades back in).
function gabe.fade(to, secs, colour)
    local now = gabe.fade_amount()
    gabe._fade = { from = now, to = math.max(0, math.min(1, tonumber(to) or 1)), at = gabe._time,
        secs = math.max(0, tonumber(secs) or 1), colour = tostring(colour or "black") }
end
function gabe.fade_amount()
    local f = gabe._fade
    if f == nil then return 0 end
    if f.secs <= 0 then return f.to end
    local k = math.max(0, math.min(1, (gabe._time - f.at) / f.secs))
    return f.from + (f.to - f.from) * k
end
-- The game ends (a title screen's Quit): Gabe Player closes,
-- the editor's Play stops.
function gabe.quit() table.insert(gabe._cmds, { what = "quit", target = "" }) end
function gabe.chosen(choice)
    local c = gabe._chosen
    if c == nil then return false end
    choice = tostring(choice or "")
    return choice == "" or c == choice
end
function gabe.choice() return gabe._chosen or "" end
-- Achievements (achievements.txt beside the scene): unlocked
-- once, shown at the top, kept with the saved games.
function gabe.unlock(name)
    name = tostring(name or "")
    if name == "" or gabe._got[name] then return end
    gabe._got[name] = true
    gabe.show_text("Achievement: " .. name, 4, "top")
    table.insert(gabe._cmds, { what = "achievement", target = name })
end
function gabe.has_achievement(name)
    return gabe._got[tostring(name or "")] == true
end
function gabe.has_save(slot)
    slot = tostring(slot or "1")
    if slot == "" then slot = "1" end
    return gabe._saves[slot] == true
end
-- A thing running a state machine of its own (`me`, the
-- script's self) is spoken to and asked about; anything else
-- talks to the player's.
local function own(me)
    if type(me) == "table" and me.id ~= nil then return gabe._own[me.id] end
    return nil
end
function gabe.signal(word, me)
    local who = nil
    if type(me) == "table" then who = me.id end
    table.insert(gabe._signals, { tostring(word), who })
end
function gabe.state(me)
    local m = own(me)
    if m ~= nil then return m.state or "" end
    return gabe._state or ""
end
function gabe.mark(name, me)
    name = string.lower(tostring(name))
    local m = own(me)
    local list = gabe._marks
    if m ~= nil then list = m.marks end
    for _, m in ipairs(list) do
        if string.lower(m) == name then return true end
    end
    return false
end
function gabe.sound(name, volume)
    table.insert(gabe._sounds, { tostring(name), tonumber(volume) or 1 })
    gabe._show_captions(name)
end
-- A thing's own sound (its Sound Component): started, stopped,
-- or played through a worn tape (0 clean .. 1 worn) from its
-- next start. The engine does it after the frame.
function gabe.sound_on(thing, on)
    table.insert(gabe._placed, { tostring(thing), on ~= false and "on" or "off", 0 })
end
function gabe.tape(thing, amount)
    table.insert(gabe._placed, { tostring(thing), "tape", tonumber(amount) or 0 })
end
-- Its subtitles (sounds/<name>.srt or .txt), each line at its
-- time, at the bottom.
function gabe._show_captions(name)
    local cues = gabe._captions[tostring(name)]
    if cues and gabe._subtitles then
        for i, c in ipairs(cues) do
            gabe._shown["bottom\0" .. tostring(name) .. "|" .. i] = { text = c.text, where = "bottom", from = gabe._time + c.start, till = gabe._time + c["end"], at = gabe._time + c.start }
        end
    end
end
function gabe.subtitles(on) gabe._subtitles = on ~= false end
function gabe.entities()
    local names = {}
    for name in pairs(gabe._entities) do
        if string.byte(name, 1) ~= 35 then names[#names + 1] = name end -- not the id keys
    end
    table.sort(names)
    return names
end

-- GabeLogic: each value box notes what it gave, for the canvas to show on
-- its wires (`gabe._w` wraps the value and gives it back unchanged).
gabe._NIL = "\0nil"
function gabe._w(me, box, v)
    -- nil is kept as a mark (a nil in a table is no entry at all).
    gabe._wires[tostring(me and (me._key or me.id) or 0) .. ":" .. tostring(box)] = if v == nil then gabe._NIL else v
    return v
end

-- GabeLogic's own helpers for its boxes (Smooth, Place of, Mix colours).
-- When GabeLogic plugs into Gabe Engine these come with it.
function gabe.smooth(me, key, target, secs)
    me._smooth = me._smooth or {}
    local now = gabe._time
    local s = me._smooth[key]
    if s == nil then
        me._smooth[key] = { v = target, t = now }
        return target
    end
    local dt = now - s.t
    s.t = now
    local k = (secs or 0) <= 0 and 1 or (1 - math.exp(-dt * 3 / secs))
    s.v = s.v + (target - s.v) * k
    return s.v
end
function gabe.place(name)
    local e = gabe._entities[name]
    if e == nil then return { x = 0, y = 0, z = 0 } end
    return { x = e.x, y = e.y, z = e.z }
end
function gabe.mix(a, b, t)
    t = math.clamp(t or 0.5, 0, 1)
    return { r = a.r + (b.r - a.r) * t, g = a.g + (b.g - a.g) * t, b = a.b + (b.b - a.b) * t }
end
-- GabeLogic 1.2: lists, remembering and weighted picks (the boxes Item of
-- list, Random item, List has, Remember, Remembered, Add to remembered
-- list, Random pick).
function gabe.item(list, n)
    if type(list) ~= "table" or #list == 0 then return nil end
    n = math.floor(tonumber(n) or 1)
    return list[((n - 1) % #list) + 1]
end
function gabe.any_item(list)
    if type(list) ~= "table" or #list == 0 then return nil end
    return list[math.random(#list)]
end
function gabe.has(list, v)
    if type(list) ~= "table" then return false end
    for _, x in ipairs(list) do
        if x == v then return true end
    end
    return false
end
function gabe.remember(me, name, v)
    me._mem = me._mem or {}
    me._mem[tostring(name)] = v
end
function gabe.recall(me, name, default)
    local v = me._mem and me._mem[tostring(name)]
    if v == nil then return default end
    return v
end
function gabe.add_to(me, name, v)
    me._mem = me._mem or {}
    local l = me._mem[tostring(name)]
    if type(l) ~= "table" then
        l = {}
        me._mem[tostring(name)] = l
    end
    table.insert(l, v)
end
function gabe.weighted(...)
    local w = { ... }
    local total = 0
    for _, x in ipairs(w) do total = total + math.max(0, tonumber(x) or 0) end
    if total <= 0 then return 1 end
    local r = math.random() * total
    for i, x in ipairs(w) do
        r = r - math.max(0, tonumber(x) or 0)
        if r < 0 then return i end
    end
    return #w
end
