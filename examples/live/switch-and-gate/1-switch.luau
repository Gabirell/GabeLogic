-- Patch: Switch
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Stand on the switch [1]
    local n1 = gabe.distance(self, "#2" --[[Player]]) <= 1.2
    if n1 and not self._n1 then
        -- Set number [2]
        gabe.set("open", 1)
        -- Set property [4]
        gabe.set_prop(("#" .. self.id), "colour", 0.2, 1, 0.4)
    elseif self._n1 and not n1 then
        -- Set number [3]
        gabe.set("open", 0)
        -- Set property [5]
        gabe.set_prop(("#" .. self.id), "colour", 0.6, 0.6, 0.6)
    end
    self._n1 = n1
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 gets_near 0 60 {"icon":"🔘"}
@2 set_number 280 20
@3 set_number 280 200
@4 set_property 540 20
@5 set_property 540 220
]]