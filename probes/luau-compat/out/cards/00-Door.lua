-- Made from this entity's Logic graph.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Gets near
    local n1 = gabe.distance(self, "#2" --[[Thing 2]]) <= 2
    if n1 and not self._n1 then
        gabe.turn_over(self, "#1" --[[Thing 1]], 90, 0.8)
        gabe.sound("door", 1)
    elseif self._n1 and not n1 then
        gabe.turn_over(self, "#1" --[[Thing 1]], -90, 0.8)
    end
    self._n1 = n1
end
