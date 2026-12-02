-- Patch: Says hi
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Gets near [1]
    local n1 = gabe.distance(self, "#2" --[[Player]]) <= 2
    if n1 and not self._n1 then
        -- Turn to face [2]
        local t2 = gabe.find("#2" --[[Player]])
        if t2 then self.yaw = math.deg((math.atan2 or math.atan)(t2.x - self.x, t2.z - self.z)) end
        -- Show text on screen [3]
        gabe.show_text("Hi!", 3, "bottom", self.id)
        -- Play movement [4]
        gabe.play(self, "Wave", false, ("#" .. self.id))
    elseif self._n1 and not n1 then
    end
    self._n1 = n1
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 gets_near 0 0
@2 face 250 0
@3 show_text 500 0
@4 play 750 0
]]