-- Patch: Guard
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Every frame [1]
    -- If [2]
    local can_see_3: boolean = gabe.sees(self, "#2" --[[Player]], 10, 120)
    if can_see_3 then
        -- Walk to [4]
        gabe.walk_to(self, "#2" --[[Player]], 2.5)
    else
        -- Stop walking [5]
        self.move = nil
    end

    -- Sees [6]
    local s6 = gabe.sees(self, "#2" --[[Player]], 10, 120)
    if s6 and not self._s6 then
        -- Show text on screen [7]
        gabe.show_text("Hey! Stop!", 2, "bottom", self.id)
        -- Play sound [8]
        gabe.sound("beep", 1)
    elseif self._s6 and not s6 then
    end
    self._s6 = s6
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_frame 0 0
@2 if 250 0
@3 can_see 0 110
@4 walk_to 500 0
@5 stop_walking 500 123
@6 sees 0 233
@7 show_text 250 220
@8 play_sound 500 220
]]