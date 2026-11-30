-- Made from this entity's Logic graph.

function update(self, dt)
    -- Gets near
    local n1 = gabe.distance(self, "#7" --[[Thing 7]]) <= 1.2
    if n1 and not self._n1 then
    elseif self._n1 and not n1 then
    end
    self._n1 = n1
end
