-- Patch: Die
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Key pressed [1]
    local down1 = gabe.key("R")
    if down1 and not self._k1 then
        -- Show text on screen [3]
        local random_whole_number_6: number = math.random(math.floor(1), math.floor(6))
        local join_text_5: string = ("Rolled a " .. tostring(random_whole_number_6))
        gabe.show_text(join_text_5, 2, "middle", self.id)
    end
    self._k1 = down1

    -- Key pressed [2]
    local down2 = gabe.key("PadA")
    if down2 and not self._k2 then
        -- Show text on screen [4]
        local random_whole_number_6: number = math.random(math.floor(1), math.floor(6))
        local join_text_5: string = ("Rolled a " .. tostring(random_whole_number_6))
        gabe.show_text(join_text_5, 2, "middle", self.id)
    end
    self._k2 = down2

    -- Key pressed [7]
    local down7 = gabe.key("T")
    if down7 and not self._k7 then
        -- Each time the other [8]
        self._tg8 = not self._tg8
        if self._tg8 then
            -- Set colour [9]
            gabe.set_prop(("#" .. self.id), "colour", ({ r = 1, g = 0.8, b = 0.2 }).r, ({ r = 1, g = 0.8, b = 0.2 }).g, ({ r = 1, g = 0.8, b = 0.2 }).b)
        else
            -- Set colour [10]
            gabe.set_prop(("#" .. self.id), "colour", ({ r = 0.9, g = 0.9, b = 0.9 }).r, ({ r = 0.9, g = 0.9, b = 0.9 }).g, ({ r = 0.9, g = 0.9, b = 0.9 }).b)
        end
    end
    self._k7 = down7
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 key_pressed 0 40
@2 key_pressed 0 160 {"icon":"🎮","note":"a gamepad's A button"}
@3 show_text 520 40
@4 show_text 520 200
@5 join_text 260 300
@6 random_whole 0 340
@7 key_pressed 0 520
@8 toggle 260 520
@9 set_colour 520 460
@10 set_colour 520 620
]]