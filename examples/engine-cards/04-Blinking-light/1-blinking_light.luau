-- Patch: Blinking light
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Every so often [1]
    if self._t1 == nil then self._t1 = true and 1 or 0 end
    self._t1 = self._t1 + dt
    if self._t1 >= 1 then
        self._t1 = self._t1 - 1
        -- Show or hide [2]
        gabe.set_visible("#1" --[[Blinking light]], false)
        -- Wait [3]
        gabe.after(self, 0.5, function()
            -- Show or hide [4]
            gabe.set_visible("#1" --[[Blinking light]], true)
        end)
    end
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_seconds 0 0
@2 show_thing 250 0
@3 wait 500 0
@4 show_thing 750 0
]]