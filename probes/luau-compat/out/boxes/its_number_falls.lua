-- Made from this entity's Logic graph.

function update(self, dt)
    -- Its number falls to
    if gabe.has_its(("#" .. self.id), "health") then
        local f1 = gabe.its(("#" .. self.id), "health") <= 0
        if f1 and not self._f1 then
        end
        self._f1 = f1
    end
end
