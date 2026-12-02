-- Patch: Greets on a key
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Key pressed [1]
    local down1 = gabe.key("E")
    if down1 and not self._k1 then
        -- If [2]
        local distance_to_4: number = gabe.distance(self, "#2" --[[Player]])
        local less_than_3: boolean = (distance_to_4 < 2)
        if less_than_3 then
            -- Turn to face [5]
            local t5 = gabe.find("#2" --[[Player]])
            if t5 then self.yaw = math.deg((math.atan2 or math.atan)(t5.x - self.x, t5.z - self.z)) end
            -- Play movement [6]
            gabe.play(self, "Wave", false, ("#" .. self.id))
        else
        end
    end
    self._k1 = down1
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 key_pressed 0 0
@2 if 250 0
@3 less 0 110
@4 distance -250 110
@5 face 500 0
@6 play 750 0
]]