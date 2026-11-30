-- Made from this entity's Logic graph.

function start(self)
    -- On start
    gabe.move_over(self, "#7" --[[Thing 7]], 0, 1, 0, 1)
end

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)
end
