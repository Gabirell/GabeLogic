-- Made from this entity's Logic graph.

function start(self)
    -- On start
    gabe.set_visible("#1" --[[Thing 1]], false)
    gabe.after(self, 3, function()
        gabe.set_visible("#1" --[[Thing 1]], true)
    end)
end

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)
end
