-- Made from this entity's Logic graph.

function update(self, dt)
    -- Gets near
    local n1 = gabe.distance(self, "#2" --[[Thing 2]]) <= 1
    if n1 and not self._n1 then
        gabe.show_text("You win!", 0, "middle", self.id)
        gabe.sound("win", 1)
    elseif self._n1 and not n1 then
    end
    self._n1 = n1
end
