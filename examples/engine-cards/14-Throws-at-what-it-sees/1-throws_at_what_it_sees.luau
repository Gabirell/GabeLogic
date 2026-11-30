-- Patch: Throws at what it sees
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Every so often [1]
    if self._t1 == nil then self._t1 = true and 3 or 0 end
    self._t1 = self._t1 + dt
    if self._t1 >= 3 then
        self._t1 = self._t1 - 3
        -- If [2]
        local can_see_3: boolean = gabe.sees(self, "#2" --[[Player]], 10, 120)
        if can_see_3 then
            -- Make a copy [4]
            gabe.copy(self, "#3" --[[Lamp]], ("#" .. self.id), "right hand", 5)
            -- Throw [5]
            local the_copy_made_6: string = self.copy
            gabe.throw(self, the_copy_made_6, "#2" --[[Player]], 0.7, "right leg")
        else
        end
    end
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_seconds 0 0
@2 if 250 0
@3 can_see 0 110
@4 make_copy 500 0
@5 throw 750 0
@6 the_copy 500 187
]]