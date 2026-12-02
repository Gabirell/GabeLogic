-- Patch: Falls when hit
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function on_hit(self, other, speed, part)
    -- Is hit [1]
    self.hit_by = other
    self.hit_part = part
    if speed >= 2 and ("leg" == "" or string.find(part, "leg", 1, true)) then
        -- Fall down [2]
        gabe.fall(self, ("#" .. self.id), 2, 40, "")
    end
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 is_hit 0 0
@2 fall_down 250 0
]]