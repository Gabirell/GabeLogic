-- Made from this entity's Logic graph.

function start(self)
    -- On start
    gabe.set("lives", 3)
    gabe.show_text("Lives: {lives}", 0, "top", self.id)
end

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Gets near
    local n4 = gabe.distance(self, "#2" --[[Thing 2]]) <= 0.1
    if n4 and not self._n4 then
        gabe.add("lives", -1)
        gabe.put_at("#2" --[[Thing 2]], "#3" --[[Thing 3]])
        gabe.sound("hit", 1)
    elseif self._n4 and not n4 then
    end
    self._n4 = n4

    -- Number falls to
    local f8 = gabe.get("lives") <= 0
    if f8 and self._f8 == false then
        gabe.show_text("Game over", 0, "middle", self.id)
        gabe.after(self, 3, function()
            gabe.restart()
        end)
    end
    self._f8 = f8
end
