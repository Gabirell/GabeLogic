-- Patch: Heavy crate
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Key pressed [1]
    local down1 = gabe.key("E")
    if down1 and not self._k1 then
        -- Cut joints [2]
        gabe.snap(("#" .. self.id))
    end
    self._k1 = down1
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 key_pressed 0 0
@2 snap_joints 260 0
]]