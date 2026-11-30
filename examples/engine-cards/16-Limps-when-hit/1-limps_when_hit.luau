-- Patch: Limps when hit
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function on_hit(self, other, speed, part)
    -- Is hit [1]
    self.hit_by = other
    self.hit_part = part
    if speed >= 2 and ("" == "" or string.find(part, "", 1, true)) then
        -- Go limp [2]
        local part_hit_3: string = (self.hit_part or "")
        gabe.limp(self, ("#" .. self.id), part_hit_3, 0.3, 20)
    end
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 is_hit 0 0
@2 go_limp 250 0
@3 part_hit 0 110
]]