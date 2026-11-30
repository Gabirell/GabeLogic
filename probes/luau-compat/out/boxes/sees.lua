-- Made from this entity's Logic graph.

function update(self, dt)
    -- Sees
    local s1 = gabe.sees(self, "#7" --[[Thing 7]], 10, 120)
    if s1 and not self._s1 then
    elseif self._s1 and not s1 then
    end
    self._s1 = s1
end
