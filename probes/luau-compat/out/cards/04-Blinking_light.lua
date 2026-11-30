-- Made from this entity's Logic graph.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Every so often
    if self._t1 == nil then self._t1 = true and 1 or 0 end
    self._t1 = self._t1 + dt
    if self._t1 >= 1 then
        self._t1 = self._t1 - 1
        gabe.set_visible("#1" --[[Thing 1]], false)
        gabe.after(self, 0.5, function()
            gabe.set_visible("#1" --[[Thing 1]], true)
        end)
    end
end
