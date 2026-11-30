-- Made from this entity's Logic graph.

function update(self, dt)
    -- Gets near
    local n1 = gabe.distance(self, "#2" --[[Thing 2]]) <= 0.5
    if n1 and not self._n1 then
        gabe.set_active("#1" --[[Thing 1]], false)
        gabe.add("score", 1)
        gabe.show_text("Score: {score}", 0, "top", self.id)
        gabe.sound("coin", 1)
    elseif self._n1 and not n1 then
    end
    self._n1 = n1
end
