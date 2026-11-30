-- Patch: Press a key near it
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Key pressed [1]
    local down1 = gabe.key("E")
    if down1 and not self._k1 then
        -- If [2]
        local distance_to_4: number = gabe.distance(self, "#2" --[[Player]])
        local less_than_3: boolean = (distance_to_4 < 2)
        if less_than_3 then
            -- Show text on screen [5]
            gabe.show_text("Hello", 3, "bottom", self.id)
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
@5 show_text 500 0
]]