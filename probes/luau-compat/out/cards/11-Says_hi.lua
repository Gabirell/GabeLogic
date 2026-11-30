-- Made from this entity's Logic graph.

function update(self, dt)
    -- Gets near
    local n1 = gabe.distance(self, "#2" --[[Thing 2]]) <= 2
    if n1 and not self._n1 then
        local t2 = gabe.find("#2" --[[Thing 2]])
        if t2 then self.yaw = math.deg(math.atan(t2.x - self.x, t2.z - self.z)) end
        gabe.show_text("Hi!", 3, "bottom", self.id)
        gabe.play(self, "Wave", false)
    elseif self._n1 and not n1 then
    end
    self._n1 = n1
end
