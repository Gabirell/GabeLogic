-- Patch: Lift
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Gets near [1]
    local n1 = gabe.distance(self, "#2" --[[Player]]) <= 0.3
    if n1 and not self._n1 then
        -- Move thing over time [2]
        gabe.move_over(self, "#1" --[[Lift]], 0, 3, 0, 3)
        -- Wait [3]
        gabe.after(self, 5, function()
            -- Move thing over time [4]
            gabe.move_over(self, "#1" --[[Lift]], 0, -3, 0, 3)
        end)
    elseif self._n1 and not n1 then
    end
    self._n1 = n1
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 gets_near 0 0
@2 move_thing_over 250 0
@3 wait 500 0
@4 move_thing_over 750 0
]]