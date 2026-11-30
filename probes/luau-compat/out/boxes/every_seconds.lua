-- Made from this entity's Logic graph.

function update(self, dt)
    -- Every so often
    if self._t1 == nil then self._t1 = true and 2 or 0 end
    self._t1 = self._t1 + dt
    if self._t1 >= 2 then
        self._t1 = self._t1 - 2
    end
end
