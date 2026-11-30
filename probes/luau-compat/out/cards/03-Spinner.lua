-- Made from this entity's Logic graph.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Every so often
    if self._t1 == nil then self._t1 = true and 3 or 0 end
    self._t1 = self._t1 + dt
    if self._t1 >= 3 then
        self._t1 = self._t1 - 3
        gabe.turn_over(self, "#1" --[[Thing 1]], 360, 3)
    end
end
