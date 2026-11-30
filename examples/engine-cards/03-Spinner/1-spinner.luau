-- Patch: Spinner
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Every so often [1]
    if self._t1 == nil then self._t1 = true and 3 or 0 end
    self._t1 = self._t1 + dt
    if self._t1 >= 3 then
        self._t1 = self._t1 - 3
        -- Turn thing over time [2]
        gabe.turn_over(self, "#1" --[[Spinner]], 360, 3)
    end
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_seconds 0 0
@2 turn_thing_over 250 0
]]