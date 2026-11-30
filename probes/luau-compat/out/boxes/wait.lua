-- Made from this entity's Logic graph.

function start(self)
    -- On start
    gabe.after(self, 1, function()
    end)
end

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)
end
