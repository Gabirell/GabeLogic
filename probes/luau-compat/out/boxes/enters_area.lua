-- Made from this entity's Logic graph.

function update(self, dt)
    -- Enters area
    local in1 = gabe.inside(self, "#7" --[[Thing 7]])
    if in1 and not self._in1 then
    elseif self._in1 and not in1 then
    end
    self._in1 = in1
end
