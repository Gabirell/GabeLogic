-- Made from this entity's Logic graph.

function start(self)
    -- On start
    gabe.turn_over(self, "#7" --[[Thing 7]], 90, 1)
end

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)
end
