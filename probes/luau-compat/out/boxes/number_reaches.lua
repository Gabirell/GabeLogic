-- Made from this entity's Logic graph.

function update(self, dt)
    -- Number reaches
    local r1 = gabe.get("score") >= 10
    if r1 and not self._r1 then
    end
    self._r1 = r1
end
