-- Made from this entity's Logic graph.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Gets near
    local n1 = gabe.distance(self, "#2" --[[Thing 2]]) <= 0.3
    if n1 and not self._n1 then
        gabe.move_over(self, "#1" --[[Thing 1]], 0, 3, 0, 3)
        gabe.after(self, 5, function()
            gabe.move_over(self, "#1" --[[Thing 1]], 0, -3, 0, 3)
        end)
    elseif self._n1 and not n1 then
    end
    self._n1 = n1
end
