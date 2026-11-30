-- Made from this entity's Logic graph.

function update(self, dt)
    -- Key pressed
    local down1 = gabe.key("E")
    if down1 and not self._k1 then
    end
    self._k1 = down1
end
