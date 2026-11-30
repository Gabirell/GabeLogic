-- Made from this entity's Logic graph.

function update(self, dt)
    -- Number falls to
    local f1 = gabe.get("lives") <= 0
    if f1 and self._f1 == false then
    end
    self._f1 = f1
end
