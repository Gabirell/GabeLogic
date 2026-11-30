-- Made from this entity's Logic graph.

function update(self, dt)
    -- State becomes
    local b1 = gabe.state(self) == "Fall"
    if b1 and not self._b1 then
    elseif self._b1 and not b1 then
    end
    self._b1 = b1
end
