-- Patch: Floating platform
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Every so often [1]
    if self._t1 == nil then self._t1 = true and 6 or 0 end
    self._t1 = self._t1 + dt
    if self._t1 >= 6 then
        self._t1 = self._t1 - 6
        -- Move thing over time [2]
        gabe.move_over(self, "#1" --[[Floating platform]], 0, 2, 0, 2)
        -- Wait [3]
        gabe.after(self, 3, function()
            -- Move thing over time [4]
            gabe.move_over(self, "#1" --[[Floating platform]], 0, -2, 0, 2)
        end)
    end
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_seconds 0 0
@2 move_thing_over 250 0
@3 wait 500 0
@4 move_thing_over 750 0
]]