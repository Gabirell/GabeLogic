-- Patch: Goal
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Gets near [1]
    local n1 = gabe.distance(self, "#2" --[[Player]]) <= 1
    if n1 and not self._n1 then
        -- Show text on screen [2]
        gabe.show_text("You win!", 0, "middle", self.id)
        -- Play sound [3]
        gabe.sound("win", 1)
    elseif self._n1 and not n1 then
    end
    self._n1 = n1
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 gets_near 0 0
@2 show_text 250 0
@3 play_sound 250 145
]]