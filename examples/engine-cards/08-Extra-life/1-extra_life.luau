-- Patch: Extra life
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Gets near [1]
    local n1 = gabe.distance(self, "#2" --[[Player]]) <= 0.5
    if n1 and not self._n1 then
        -- Switch on or off [2]
        gabe.set_active("#1" --[[Extra life]], false)
        -- Add to number [3]
        gabe.add("lives", 1)
        -- Show text on screen [4]
        gabe.show_text("Lives: {lives}", 0, "top", self.id)
        -- Play sound [5]
        gabe.sound("win", 1)
    elseif self._n1 and not n1 then
    end
    self._n1 = n1
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 gets_near 0 0
@2 switch_thing 250 0
@3 add_number 500 0
@4 show_text 750 0
@5 play_sound 250 123
]]