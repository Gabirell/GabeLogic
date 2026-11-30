-- Made from this entity's Logic graph.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Every so often
    if self._t1 == nil then self._t1 = true and 6 or 0 end
    self._t1 = self._t1 + dt
    if self._t1 >= 6 then
        self._t1 = self._t1 - 6
        gabe.move_over(self, "#1" --[[Thing 1]], 0, 2, 0, 2)
        gabe.after(self, 3, function()
            gabe.move_over(self, "#1" --[[Thing 1]], 0, -2, 0, 2)
        end)
    end
end
