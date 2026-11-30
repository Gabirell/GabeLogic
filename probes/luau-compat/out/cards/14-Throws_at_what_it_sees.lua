-- Made from this entity's Logic graph.

function update(self, dt)
    -- Every so often
    if self._t1 == nil then self._t1 = true and 3 or 0 end
    self._t1 = self._t1 + dt
    if self._t1 >= 3 then
        self._t1 = self._t1 - 3
        if (gabe.sees(self, "#2" --[[Thing 2]], 10, 120)) then
            gabe.copy(self, "#3" --[[Thing 3]], ("#" .. self.id), "right hand", 5)
            gabe.throw(self, (self.copy), "#2" --[[Thing 2]], 0.7, "right leg")
        else
        end
    end
end
